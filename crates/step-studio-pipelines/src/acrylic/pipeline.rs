//! The acrylic applet's stage graph for an SVG (`specs/acrylic-flat-to-paint.md`,
//! "From an SVG"), computed lazily and cached.
//!
//! ```text
//! SVG ─ read ─ flatten ─┬ detect ─┬ gaps (refuse) ────────────────┐
//!                       │         └ classify (roles) ─┐            │
//!                       └─────────────────────────────┴ recolour ──┴ mesh ─ export
//! ```
//!
//! Asking for any result runs only the stages whose inputs changed since
//! their last run: the roles re-run classify and what follows, the heights,
//! size, curve tolerance and "Fill holes in base" only the mesh. The gaps
//! depend on the detected colours alone, so a file is checked once.

use super::builder::{AcrylicPipelineBuilder, Ports};
use super::{colours, gaps, model};
use crate::cache::{Cache, key_of};
use step_studio_domain::settings::{FlattenSettings, ReadSettings};
use step_studio_domain::{
    AcrylicSettings, ArtBounds, BorderMap, ColourInventory, Detection, Error, ExportOptions,
    FilledShapes, Gap, Label, LabelMap, MeshModel, Result, RgbaImage, Role, Stage, VectorArt,
    VectorModel,
};

/// The adapter for `stage`, or `NotImplemented` when none is wired in.
fn port<T: ?Sized>(adapter: &Option<Box<T>>, stage: Stage) -> Result<&T> {
    adapter.as_deref().ok_or(Error::NotImplemented(stage))
}

struct Inputs {
    /// The SVG file with its hash, computed once when it's set.
    svg: Option<(u64, Vec<u8>)>,
    settings: Option<AcrylicSettings>,
}

impl Inputs {
    fn require_settings(&self) -> Result<&AcrylicSettings> {
        self.settings
            .as_ref()
            .ok_or(Error::MissingInput("settings"))
    }
}

// The gap check and the classification reuse the nearest stages' names
// in errors: detecting colours, and mapping them (here, onto the roles).
struct Caches {
    shapes: Cache<FilledShapes>,
    art: Cache<VectorArt>,
    detection: Cache<Detection>,
    gaps: Cache<Vec<Gap>>,
    inventory: Cache<ColourInventory>,
    borders: Cache<BorderMap>,
    mesh: Cache<MeshModel>,
}

/// One acrylic project's pipeline. Set the inputs, then ask for any
/// stage's result.
pub struct AcrylicPipeline {
    ports: Ports,
    inputs: Inputs,
    caches: Caches,
}

impl AcrylicPipeline {
    pub fn builder() -> AcrylicPipelineBuilder {
        AcrylicPipelineBuilder::default()
    }

    pub(crate) fn new(ports: Ports) -> Self {
        Self {
            ports,
            inputs: Inputs {
                svg: None,
                settings: None,
            },
            caches: Caches {
                shapes: Cache::new(Stage::ReadShapes),
                art: Cache::new(Stage::FlattenShapes),
                detection: Cache::new(Stage::DetectColours),
                gaps: Cache::new(Stage::DetectColours),
                inventory: Cache::new(Stage::MapColours),
                borders: Cache::new(Stage::Recolour),
                mesh: Cache::new(Stage::Mesh),
            },
        }
    }

    /// The SVG file the project starts from.
    pub fn set_svg(&mut self, svg: Vec<u8>) {
        self.inputs.svg = Some((key_of(&svg), svg));
    }

    pub fn set_settings(&mut self, settings: AcrylicSettings) {
        self.inputs.settings = Some(settings);
    }

    pub fn settings(&self) -> Option<&AcrylicSettings> {
        self.inputs.settings.as_ref()
    }

    /// The ids of every wired exporter, vector exporters first.
    pub fn exporter_ids(&self) -> Vec<&str> {
        let vector = self.ports.vector_exporters.iter().map(|e| e.id());
        let mesh = self.ports.mesh_exporters.iter().map(|e| e.id());
        vector.chain(mesh).collect()
    }

    fn require_settings(&self) -> Result<&AcrylicSettings> {
        self.inputs.require_settings()
    }

    /// The art's bounding box in label-map pixels. Needs no settings, so
    /// it can size them.
    pub fn bounds(&mut self) -> Result<ArtBounds> {
        let key = self.ensure_detection()?;
        let labels = &self.caches.detection.get(key)?.labels;
        labels
            .bounds()
            .ok_or_else(|| Error::InvalidInput("This SVG shows nothing to print.".into()))
    }

    /// The visible shapes, labelled by fill.
    pub fn vector_art(&mut self) -> Result<&VectorArt> {
        let key = self.ensure_art()?;
        self.caches.art.get(key)
    }

    /// The detected colours and their label map.
    pub fn detection(&mut self) -> Result<&Detection> {
        let key = self.ensure_detection()?;
        self.caches.detection.get(key)
    }

    /// The gaps in the lines' outline, by both rules.
    pub fn gaps(&mut self) -> Result<&[Gap]> {
        let key = self.ensure_gaps()?;
        Ok(self.caches.gaps.get(key)?)
    }

    /// Refuses the SVG when its lines leave a gap, saying where.
    pub fn check_gaps(&mut self) -> Result<()> {
        let (gaps, detection) = (self.ensure_gaps()?, self.ensure_detection()?);
        let labels = &self.caches.detection.get(detection)?.labels;
        gaps::refuse(self.caches.gaps.get(gaps)?, labels)
    }

    /// The detected colours read as lines or base, with the user's roles.
    pub fn inventory(&mut self) -> Result<&ColourInventory> {
        let key = self.ensure_inventory()?;
        self.caches.inventory.get(key)
    }

    /// The faces in the two roles. Refused while the lines have a gap.
    pub fn border_map(&mut self) -> Result<&BorderMap> {
        let key = self.ensure_borders()?;
        self.caches.borders.get(key)
    }

    /// The recoloured art with the fixed palette, scale and heights.
    /// Assembled on each call, so the heights can change without
    /// recolouring.
    pub fn vector_model(&mut self) -> Result<VectorModel> {
        let key = self.ensure_borders()?;
        let borders = self.caches.borders.get(key)?.clone();
        Ok(model::vector_model(borders, self.require_settings()?))
    }

    pub fn mesh(&mut self) -> Result<&MeshModel> {
        let key = self.ensure_mesh()?;
        self.caches.mesh.get(key)
    }

    /// A top-down picture of the art in the two output colours, cropped to
    /// the art and no bigger than `max_side` on either side. For formats
    /// that embed a thumbnail.
    pub fn thumbnail(&mut self, max_side: u32) -> Result<RgbaImage> {
        let bounds = self.bounds()?;
        let (detection, inventory) = (self.ensure_detection()?, self.ensure_inventory()?);
        let mapping = self.caches.inventory.get(inventory)?.mapping()?;
        let detected = &self.caches.detection.get(detection)?.labels;
        let role_of = |label: &Label| match mapping.targets.get(usize::from(label.0)) {
            Some(&colour) if !label.is_outside() => Label::from(colour),
            _ => Label::OUTSIDE,
        };
        let labels = LabelMap::new(
            detected.width(),
            detected.height(),
            detected.upscale(),
            detected.labels().iter().map(role_of).collect(),
        )?;
        crate::thumbnail::render(&labels, bounds, &Role::palette(), max_side)
    }

    /// The file from the exporter with this id. Not cached: exports run
    /// only on a download.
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

    fn ensure_gaps(&mut self) -> Result<u64> {
        let up = self.ensure_detection()?;
        let key = key_of(("gaps", up));
        let finder = port(&self.ports.gaps, Stage::DetectColours)?;
        let labels = &self.caches.detection.get(up)?.labels;
        self.caches.gaps.refresh(key, || gaps::find(finder, labels))
    }

    fn ensure_inventory(&mut self) -> Result<u64> {
        let up = self.ensure_detection()?;
        let settings = self.inputs.require_settings()?;
        let (roles, cutoff) = (&settings.roles, settings.brightness_cutoff);
        let key = key_of((Stage::MapColours, up, roles, cutoff));
        let palette = &self.caches.detection.get(up)?.palette;
        self.caches
            .inventory
            .refresh(key, || colours::inventory(palette, roles, cutoff))
    }

    fn ensure_borders(&mut self) -> Result<u64> {
        self.check_gaps()?;
        let (art, inventory) = (self.ensure_art()?, self.ensure_inventory()?);
        let vector = port(&self.ports.vector, Stage::Recolour)?;
        let inventory = self.caches.inventory.get(inventory)?;
        let key = key_of((Stage::Recolour, art, inventory.mapping()?));
        let art = self.caches.art.get(art)?;
        self.caches
            .borders
            .refresh(key, || colours::recolour(vector, art, inventory))
    }

    fn ensure_mesh(&mut self) -> Result<u64> {
        let borders = self.ensure_borders()?;
        let settings = self.inputs.require_settings()?;
        let mesh_settings = model::mesh_settings(settings);
        let key = key_of((Stage::Mesh, borders, settings_key(settings), mesh_settings));
        let mesher = port(&self.ports.mesher, Stage::Mesh)?;
        let triangulator = port(&self.ports.triangulator, Stage::Mesh)?;
        let border_map = self.caches.borders.get(borders)?;
        self.caches.mesh.refresh(key, || {
            let model = model::vector_model(border_map.clone(), settings);
            mesher.build(&model, &mesh_settings, triangulator)
        })
    }
}

/// What the mesh takes from the settings: the extrusion and the scale,
/// never the roles (those reach it through the border map).
fn settings_key(settings: &AcrylicSettings) -> u64 {
    let model = model::vector_model(BorderMap::default(), settings);
    key_of((model.scale, model.extrusion))
}
