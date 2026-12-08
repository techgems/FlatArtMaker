//! One project's pipeline, in plain Rust. [`crate::Engine`] wraps it for
//! JavaScript; keeping the logic here lets it be tested natively.

use crate::types::{LoadedSvgInfo, MappedInfo, MeshPartInfo, Report, Slicer};
use crate::wiring;
use step_studio_domain::settings::PrintScale;
use step_studio_domain::{
    DroppedEdit, EditLog, Error, ExportOptions, Label, Mesh, Mm, MmPerPx, Result, Settings,
    VectorModel,
};
use step_studio_pipelines::{FlatArtPipeline, THUMBNAIL_SIDE};

/// The default print size: the art's longest side (SPEC "X/Y size").
const DEFAULT_LONGEST_SIDE: Mm = Mm(100.0);

/// One open project. Its pipeline caches every stage, so a call re-runs only
/// what its inputs changed.
pub struct Project {
    pipeline: FlatArtPipeline,
}

impl Project {
    pub fn new() -> Result<Self> {
        Ok(Self {
            pipeline: wiring::pipeline()?,
        })
    }

    /// Starts the project over on an SVG file (SPEC "SVG input" in
    /// `specs/flat-art.md`): no edits, and the defaults sized to
    /// [`DEFAULT_LONGEST_SIDE`]. No colour count is set, so every detected
    /// colour is an output colour.
    pub fn load_svg(&mut self, svg: &[u8]) -> Result<LoadedSvgInfo> {
        self.pipeline.set_svg(svg.to_vec());
        self.pipeline.set_edits(EditLog::new());
        // Any scale will do to find the art's bounds.
        self.pipeline
            .set_settings(Settings::with_defaults(PrintScale::new(MmPerPx(1.0))?));
        let bounds = self.pipeline.bounds()?;
        let scale =
            PrintScale::from_longest_side(DEFAULT_LONGEST_SIDE, bounds.width, bounds.height)?;
        let settings = Settings::with_defaults(scale);
        self.pipeline.set_settings(settings.clone());
        Ok(LoadedSvgInfo { bounds, settings })
    }

    pub fn set_settings(&mut self, settings: Settings) {
        self.pipeline.set_settings(settings);
    }

    pub fn apply_edits(&mut self, log: EditLog) {
        self.pipeline.set_edits(log);
    }

    pub fn mapped(&mut self) -> Result<MappedInfo> {
        let detected = self.pipeline.detection()?.palette.clone();
        let mapped = self.pipeline.mapped()?;
        Ok(MappedInfo {
            width: mapped.labels.width(),
            height: mapped.labels.height(),
            outside: Label::OUTSIDE.0,
            palette: mapped.palette.clone(),
            detected,
            mapping: mapped.mapping.clone(),
            similarity: mapped.similarity.clone(),
        })
    }

    /// The output label map as the user sees it, painted (step 5), one
    /// `u16` per source pixel: an `OutputColourId`, or
    /// [`MappedInfo::outside`]. A new paint fills an area of this map.
    pub fn output_labels(&mut self) -> Result<Vec<u16>> {
        let labels = self.pipeline.painted()?.labels();
        Ok(labels.iter().map(|l| l.0).collect())
    }

    /// The detected label map (step 3), one `u16` per source pixel: an
    /// index into [`MappedInfo::detected`], or [`MappedInfo::outside`].
    pub fn detected_labels(&mut self) -> Result<Vec<u16>> {
        let labels = self.pipeline.detection()?.labels.labels();
        Ok(labels.iter().map(|l| l.0).collect())
    }

    pub fn vector_model(&mut self) -> Result<VectorModel> {
        self.pipeline.vector_model()
    }

    /// The edit-log operations that couldn't be applied (mapping only, so
    /// the colour editor can show them without recolouring).
    pub fn dropped_edits(&mut self) -> Result<Vec<DroppedEdit>> {
        Ok(self.pipeline.mapped()?.dropped_edits.clone())
    }

    pub fn report(&mut self) -> Result<Report> {
        let dropped_edits = self.pipeline.mapped()?.dropped_edits.clone();
        Ok(Report { dropped_edits })
    }

    pub fn mesh_parts(&mut self) -> Result<Vec<MeshPartInfo>> {
        let model = self.pipeline.mesh()?;
        Ok(model
            .parts
            .iter()
            .map(|part| MeshPartInfo {
                kind: part.kind,
                colour: part.colour,
                name: model.part_name(part).unwrap_or_default().to_owned(),
                display: model
                    .palette
                    .get(part.colour)
                    .map_or(step_studio_domain::Rgb { r: 0, g: 0, b: 0 }, |c| c.display),
                slot: model.slot(part).map(|s| s.get()),
            })
            .collect())
    }

    fn part_mesh(&mut self, part: usize) -> Result<&Mesh> {
        let parts = &self.pipeline.mesh()?.parts;
        let count = parts.len();
        parts
            .get(part)
            .map(|p| &p.mesh)
            .ok_or_else(|| Error::InvalidInput(format!("no part {part}: there are {count}")))
    }

    /// The part's vertices as x, y, z triples in mm, z up.
    pub fn mesh_positions(&mut self, part: usize) -> Result<Vec<f32>> {
        let mesh = self.part_mesh(part)?;
        Ok(mesh
            .vertices
            .iter()
            .flat_map(|v| [v.x.0 as f32, v.y.0 as f32, v.z.0 as f32])
            .collect())
    }

    /// The part's triangles as vertex-index triples, anticlockwise seen from
    /// outside.
    pub fn mesh_indices(&mut self, part: usize) -> Result<Vec<u32>> {
        let mesh = self.part_mesh(part)?;
        Ok(mesh.triangles.iter().flatten().copied().collect())
    }

    /// The same file the CLI writes for the same SVG, settings and edits.
    pub fn export_3mf(&mut self, slicer: Slicer, name: &str) -> Result<Vec<u8>> {
        let options = ExportOptions {
            name: name.to_owned(),
            thumbnail: Some(self.pipeline.thumbnail(THUMBNAIL_SIDE)?),
        };
        self.pipeline.export(slicer.exporter(), &options)
    }

    pub fn export_svg(&mut self, name: &str) -> Result<Vec<u8>> {
        let options = ExportOptions {
            name: name.to_owned(),
            thumbnail: None,
        };
        self.pipeline.export("svg", &options)
    }
}
