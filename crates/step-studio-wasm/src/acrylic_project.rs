//! One acrylic project's pipeline, in plain Rust. [`crate::AcrylicEngine`]
//! wraps it for JavaScript; keeping the logic here lets it be tested
//! natively.

use crate::project::DEFAULT_LONGEST_SIDE;
use crate::types::{AcrylicReport, LoadedAcrylicSvg, MeshPartInfo, Slicer};
use crate::{mesh_buffers, wiring};
use step_studio_domain::settings::PrintScale;
use step_studio_domain::{
    AcrylicSettings, ColourInventory, Error, ExportOptions, Label, Result, VectorModel,
};
use step_studio_pipelines::{AcrylicPipeline, THUMBNAIL_SIDE};

/// One open acrylic project. Its pipeline caches every stage, so a call
/// re-runs only what its inputs changed.
pub struct AcrylicProject {
    pipeline: AcrylicPipeline,
}

impl AcrylicProject {
    pub fn new() -> Result<Self> {
        Ok(Self {
            pipeline: wiring::acrylic_pipeline()?,
        })
    }

    /// Starts the project over on an SVG file
    /// (`specs/acrylic-flat-to-paint.md`, "From an SVG"): the applet's
    /// defaults sized to [`DEFAULT_LONGEST_SIDE`], and no roles chosen.
    /// Refuses the file for a gap in its lines. Builds nothing: the
    /// inventory's verdict says whether the pre-screen asks first.
    pub fn load_svg(&mut self, svg: &[u8]) -> Result<LoadedAcrylicSvg> {
        self.pipeline.set_svg(svg.to_vec());
        let bounds = self.pipeline.bounds()?;
        self.pipeline.check_gaps()?;
        let scale =
            PrintScale::from_longest_side(DEFAULT_LONGEST_SIDE, bounds.width, bounds.height)?;
        let settings = AcrylicSettings::with_defaults(scale);
        self.pipeline.set_settings(settings.clone());
        let inventory = self.pipeline.inventory()?.clone();
        let labels = &self.pipeline.detection()?.labels;
        Ok(LoadedAcrylicSvg {
            bounds,
            settings,
            inventory,
            width: labels.width(),
            height: labels.height(),
            outside: Label::OUTSIDE.0,
        })
    }

    /// The settings, the colour roles among them.
    pub fn set_settings(&mut self, settings: AcrylicSettings) {
        self.pipeline.set_settings(settings);
    }

    /// The colours with their roles under the current settings, and the
    /// verdict. Builds nothing.
    pub fn inventory(&mut self) -> Result<ColourInventory> {
        Ok(self.pipeline.inventory()?.clone())
    }

    /// The detected label map, one `u16` per source pixel: an index into
    /// the inventory's colours, or [`LoadedAcrylicSvg::outside`]. For the
    /// pre-screen's picture.
    pub fn detected_labels(&mut self) -> Result<Vec<u16>> {
        let labels = self.pipeline.detection()?.labels.labels();
        Ok(labels.iter().map(|l| l.0).collect())
    }

    /// The model for the STEP module (`step-studio-wasm-step`).
    pub fn vector_model(&mut self) -> Result<VectorModel> {
        self.pipeline.vector_model()
    }

    /// Builds the model.
    pub fn report(&mut self) -> Result<AcrylicReport> {
        let parts = mesh_buffers::part_infos(self.pipeline.mesh()?);
        let bounds = self.pipeline.bounds()?;
        let inventory = self.pipeline.inventory()?.clone();
        let scale = self
            .pipeline
            .settings()
            .ok_or(Error::MissingInput("settings"))?
            .scale;
        let (width, height) = scale.size(bounds.width, bounds.height);
        Ok(AcrylicReport {
            width_mm: width.0,
            height_mm: height.0,
            parts,
            colour_warning: !inventory.black_and_white,
            inventory,
        })
    }

    pub fn mesh_parts(&mut self) -> Result<Vec<MeshPartInfo>> {
        Ok(mesh_buffers::part_infos(self.pipeline.mesh()?))
    }

    /// The part's vertices as x, y, z triples in mm, z up.
    pub fn mesh_positions(&mut self, part: usize) -> Result<Vec<f32>> {
        mesh_buffers::positions(self.pipeline.mesh()?, part)
    }

    /// The part's triangles as vertex-index triples.
    pub fn mesh_indices(&mut self, part: usize) -> Result<Vec<u32>> {
        mesh_buffers::indices(self.pipeline.mesh()?, part)
    }

    /// The same file the CLI writes for the same SVG and settings.
    pub fn export_3mf(&mut self, slicer: Slicer, name: &str) -> Result<Vec<u8>> {
        let options = ExportOptions {
            name: name.to_owned(),
            thumbnail: Some(self.pipeline.thumbnail(THUMBNAIL_SIDE)?),
        };
        self.pipeline.export(slicer.exporter(), &options)
    }
}
