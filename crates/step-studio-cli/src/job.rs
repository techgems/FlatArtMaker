//! What to make, and a pipeline set up to make it.

use crate::wiring;
use step_studio_domain::settings::{LayerHeight, OutputColourTarget, PrintScale};
use step_studio_domain::{EditLog, Error, Mm, MmPerPx, Result, Settings};
use step_studio_pipelines::FlatArtPipeline;

/// Which slicer the 3MF is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slicer {
    Prusa,
    Bambu,
}

impl Slicer {
    /// The pipeline's exporter id.
    pub fn exporter(self) -> &'static str {
        match self {
            Slicer::Prusa => "3mf-prusa",
            Slicer::Bambu => "3mf-bambu",
        }
    }
}

/// One run: the SVG, the settings the CLI exposes, and the edits.
#[derive(Debug, Clone)]
pub struct Job {
    /// A finished colour SVG (SPEC "SVG input" in `specs/flat-art.md`).
    pub svg: Vec<u8>,
    /// How many output colours to merge the detected colours down to.
    /// `None`: every detected colour is its own output colour.
    pub output_colours: Option<u16>,
    /// B in mm; 0 means no base.
    pub base: f64,
    /// C in mm.
    pub layer: f64,
    /// The art's width in mm.
    pub size_x: f64,
    pub edits: EditLog,
}

impl Job {
    /// The SPEC defaults for an SVG file.
    pub fn svg(svg: Vec<u8>) -> Self {
        Self {
            svg,
            output_colours: None,
            base: 3.4,
            layer: 1.0,
            size_x: 100.0,
            edits: EditLog::new(),
        }
    }

    fn settings(&self, scale: PrintScale) -> Result<Settings> {
        let mut settings = Settings::with_defaults(scale);
        settings.advanced.output_colours = self
            .output_colours
            .map(OutputColourTarget::new)
            .transpose()?;
        settings.base_height = LayerHeight::optional(Mm(self.base))?;
        settings.colour_height = LayerHeight::new(Mm(self.layer))?;
        Ok(settings)
    }

    /// A wired pipeline with the SVG, edits and settings set. The scale
    /// comes from the art's width once the SVG is read.
    pub fn pipeline(&self) -> Result<FlatArtPipeline> {
        if !(self.size_x.is_finite() && self.size_x > 0.0) {
            return Err(Error::InvalidInput(format!(
                "the X size must be above 0 mm, got {}",
                self.size_x
            )));
        }
        let mut pipeline = wiring::pipeline()?;
        pipeline.set_svg(self.svg.clone());
        pipeline.set_edits(self.edits.clone());
        pipeline.set_settings(self.settings(PrintScale::new(MmPerPx(1.0))?)?);
        let width = pipeline.bounds()?.width;
        let scale = PrintScale::new(MmPerPx(self.size_x / f64::from(width)))?;
        pipeline.set_settings(self.settings(scale)?);
        Ok(pipeline)
    }
}
