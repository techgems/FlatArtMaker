//! The stage graph (SPEC "Pipeline" in `specs/flat-art.md`, steps 1–7),
//! computed lazily and cached.
//!
//! ```text
//! SVG ─1 read─ 2 flatten ─┬ 3 detect ─4 map─ (5 paint, for the label map shown) ┐
//!                         └──────────────────── 5 recolour (edit log) ──────────┴─ 6 mesh ─ 7 export
//! ```
//!
//! Asking for any result runs only the stages whose inputs changed since
//! their last run.

use super::builder::Ports;
use crate::FlatArtPipelineBuilder;
use crate::cache::{Cache, key_of};
use step_studio_domain::settings::{FlattenSettings, ReadSettings};
use step_studio_domain::{
    ArtBounds, BorderMap, Detection, EditLog, Error, ExportOptions, FilledShapes, LabelMap,
    MappedColours, MeshModel, Result, RgbaImage, Settings, Stage, VectorArt, VectorModel,
};

/// The adapter for `stage`, or `NotImplemented` when none is wired in.
fn port<T: ?Sized>(adapter: &Option<Box<T>>, stage: Stage) -> Result<&T> {
    adapter.as_deref().ok_or(Error::NotImplemented(stage))
}

struct Inputs {
    /// The SVG file with its hash, computed once when it's set.
    svg: Option<(u64, Vec<u8>)>,
    settings: Option<Settings>,
    edits: EditLog,
}

struct Caches {
    shapes: Cache<FilledShapes>,
    art: Cache<VectorArt>,
    detection: Cache<Detection>,
    mapped: Cache<MappedColours>,
    painted: Cache<LabelMap>,
    borders: Cache<BorderMap>,
    mesh: Cache<MeshModel>,
}

/// One project's pipeline. Set the inputs, then ask for any stage's result.
pub struct FlatArtPipeline {
    ports: Ports,
    inputs: Inputs,
    caches: Caches,
}

impl FlatArtPipeline {
    pub fn builder() -> FlatArtPipelineBuilder {
        FlatArtPipelineBuilder::default()
    }

    pub(crate) fn new(ports: Ports) -> Self {
        Self {
            ports,
            inputs: Inputs {
                svg: None,
                settings: None,
                edits: EditLog::new(),
            },
            caches: Caches {
                shapes: Cache::new(Stage::ReadShapes),
                art: Cache::new(Stage::FlattenShapes),
                detection: Cache::new(Stage::DetectColours),
                mapped: Cache::new(Stage::MapColours),
                painted: Cache::new(Stage::Paint),
                borders: Cache::new(Stage::Recolour),
                mesh: Cache::new(Stage::Mesh),
            },
        }
    }

    /// The SVG file the project starts from.
    pub fn set_svg(&mut self, svg: Vec<u8>) {
        self.inputs.svg = Some((key_of(&svg), svg));
    }

    pub fn set_settings(&mut self, settings: Settings) {
        self.inputs.settings = Some(settings);
    }

    pub fn set_edits(&mut self, edits: EditLog) {
        self.inputs.edits = edits;
    }

    pub fn settings(&self) -> Option<&Settings> {
        self.inputs.settings.as_ref()
    }

    /// The ids of every wired exporter, vector exporters first.
    pub fn exporter_ids(&self) -> Vec<&str> {
        let vector = self.ports.vector_exporters.iter().map(|e| e.id());
        let mesh = self.ports.mesh_exporters.iter().map(|e| e.id());
        vector.chain(mesh).collect()
    }

    fn require_settings(&self) -> Result<&Settings> {
        self.inputs
            .settings
            .as_ref()
            .ok_or(Error::MissingInput("settings"))
    }

    /// The art's bounding box in label-map pixels, from the rasterised shapes.
    pub fn bounds(&mut self) -> Result<ArtBounds> {
        let key = self.ensure_detection()?;
        let labels = &self.caches.detection.get(key)?.labels;
        labels
            .bounds()
            .ok_or_else(|| Error::InvalidInput("This SVG shows nothing to print.".into()))
    }

    /// Step 2: the visible shapes, labelled by fill.
    pub fn vector_art(&mut self) -> Result<&VectorArt> {
        let key = self.ensure_art()?;
        self.caches.art.get(key)
    }

    /// Step 3.
    pub fn detection(&mut self) -> Result<&Detection> {
        let key = self.ensure_detection()?;
        self.caches.detection.get(key)
    }

    /// Step 4.
    pub fn mapped(&mut self) -> Result<&MappedColours> {
        let key = self.ensure_mapped()?;
        self.caches.mapped.get(key)
    }

    /// Step 5, region painting: the label map the editor shows.
    pub fn painted(&mut self) -> Result<&LabelMap> {
        let key = self.ensure_painted()?;
        self.caches.painted.get(key)
    }

    /// Step 5, recolouring: the shapes as shared borders in output colours.
    pub fn border_map(&mut self) -> Result<&BorderMap> {
        let key = self.ensure_borders()?;
        self.caches.borders.get(key)
    }

    /// The recoloured art with its palette, scale and heights. Assembled on
    /// each call, so the heights can change without recolouring.
    pub fn vector_model(&mut self) -> Result<VectorModel> {
        let (borders, mapped) = (self.ensure_borders()?, self.ensure_mapped()?);
        let settings = self.require_settings()?;
        Ok(VectorModel {
            borders: self.caches.borders.get(borders)?.clone(),
            palette: self.caches.mapped.get(mapped)?.palette.clone(),
            scale: settings.scale,
            extrusion: settings.extrusion(),
        })
    }

    /// Step 6.
    pub fn mesh(&mut self) -> Result<&MeshModel> {
        let key = self.ensure_mesh()?;
        self.caches.mesh.get(key)
    }

    /// A top-down picture of the painted art in its output colours, cropped
    /// to the art and no bigger than `max_side` on either side. For formats
    /// that embed a thumbnail.
    pub fn thumbnail(&mut self, max_side: u32) -> Result<RgbaImage> {
        let bounds = self.bounds()?;
        let (mapped, painted) = (self.ensure_mapped()?, self.ensure_painted()?);
        let palette = &self.caches.mapped.get(mapped)?.palette;
        let labels = self.caches.painted.get(painted)?;
        crate::thumbnail::render(labels, bounds, palette, max_side)
    }

    /// Step 7: the file from the exporter with this id. Not cached: exports
    /// run only on a download.
    pub fn export(&mut self, id: &str, options: &ExportOptions) -> Result<Vec<u8>> {
        if self.ports.vector_exporters.is_empty() && self.ports.mesh_exporters.is_empty() {
            return Err(Error::NotImplemented(Stage::Export));
        }
        if let Some(i) = self
            .ports
            .vector_exporters
            .iter()
            .position(|e| e.id() == id)
        {
            let model = self.vector_model()?;
            return self.ports.vector_exporters[i].export(&model, options);
        }
        if let Some(i) = self.ports.mesh_exporters.iter().position(|e| e.id() == id) {
            let key = self.ensure_mesh()?;
            let model = self.caches.mesh.get(key)?;
            return self.ports.mesh_exporters[i].export(model, options);
        }
        Err(Error::UnknownExporter(id.to_owned()))
    }

    // Each `ensure_*` brings its stage up to date and returns its cache key.

    fn ensure_shapes(&mut self) -> Result<u64> {
        let Some((svg_key, svg)) = &self.inputs.svg else {
            return Err(Error::MissingInput("SVG"));
        };
        let settings = ReadSettings::SVG;
        let key = key_of((Stage::ReadShapes, svg_key, settings));
        let reader = port(&self.ports.reader, Stage::ReadShapes)?;
        self.caches
            .shapes
            .refresh(key, || reader.read(svg, &settings))
    }

    fn ensure_art(&mut self) -> Result<u64> {
        let up = self.ensure_shapes()?;
        let settings = FlattenSettings::SVG;
        let key = key_of((Stage::FlattenShapes, up, settings));
        let flattener = port(&self.ports.flattener, Stage::FlattenShapes)?;
        let shapes = self.caches.shapes.get(up)?;
        self.caches
            .art
            .refresh(key, || flattener.flatten(shapes, &settings))
    }

    fn ensure_detection(&mut self) -> Result<u64> {
        let up = self.ensure_art()?;
        let key = key_of((Stage::DetectColours, up));
        let vector = port(&self.ports.vector, Stage::DetectColours)?;
        let art = self.caches.art.get(up)?;
        self.caches.detection.refresh(key, || vector.rasterize(art))
    }

    fn ensure_mapped(&mut self) -> Result<u64> {
        let up = self.ensure_detection()?;
        let detection = self.caches.detection.get(up)?;
        // With no colour count set, every detected colour is kept.
        let settings = self
            .require_settings()?
            .mapping(detection.palette.colours().len())?;
        let edits = &self.inputs.edits;
        let key = key_of((Stage::MapColours, up, settings, edits.active()));
        let mapper = port(&self.ports.mapper, Stage::MapColours)?;
        self.caches
            .mapped
            .refresh(key, || mapper.map(detection, edits, &settings))
    }

    // Painting keys on the content it uses from mapping (the label map, the
    // paints), not on mapping's key. So a rename or colour change doesn't
    // re-run it.
    fn ensure_painted(&mut self) -> Result<u64> {
        let up = self.ensure_mapped()?;
        let raster = port(&self.ports.raster, Stage::Paint)?;
        let mapped = self.caches.mapped.get(up)?;
        let (labels, paints) = (&mapped.labels, &mapped.paints);
        let key = key_of((Stage::Paint, labels, paints));
        self.caches
            .painted
            .refresh(key, || raster.paint(labels, paints))
    }

    fn ensure_borders(&mut self) -> Result<u64> {
        let (art, mapped) = (self.ensure_art()?, self.ensure_mapped()?);
        let vector = port(&self.ports.vector, Stage::Recolour)?;
        let mapped = self.caches.mapped.get(mapped)?;
        let (mapping, paints) = (&mapped.mapping, &mapped.paints);
        let key = key_of((Stage::Recolour, art, mapping, paints));
        let art = self.caches.art.get(art)?;
        self.caches
            .borders
            .refresh(key, || vector.recolour(art, mapping, paints))
    }

    fn ensure_mesh(&mut self) -> Result<u64> {
        let (borders, mapped) = (self.ensure_borders()?, self.ensure_mapped()?);
        let settings = self.require_settings()?;
        let (scale, extrusion, mesh_settings) =
            (settings.scale, settings.extrusion(), settings.mesh());
        let mesher = port(&self.ports.mesher, Stage::Mesh)?;
        let triangulator = port(&self.ports.triangulator, Stage::Mesh)?;
        let border_map = self.caches.borders.get(borders)?;
        let palette = &self.caches.mapped.get(mapped)?.palette;
        let key = key_of((
            Stage::Mesh,
            borders,
            palette,
            scale,
            extrusion,
            mesh_settings,
        ));
        self.caches.mesh.refresh(key, || {
            let model = VectorModel {
                borders: border_map.clone(),
                palette: palette.clone(),
                scale,
                extrusion,
            };
            mesher.build(&model, &mesh_settings, triangulator)
        })
    }
}
