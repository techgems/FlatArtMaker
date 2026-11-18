//! What to make, and a pipeline set up to make it.

use crate::wiring;
use flatart_domain::settings::{LayerHeight, MinFeatureWidth, OutputColourTarget, PrintScale};
use flatart_domain::{EditLog, Error, Mm, MmPerPx, Result, RgbaImage, Settings};
use flatart_pipeline::Pipeline;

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

/// Which library fits the curves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Fitter {
    /// kurbo (the default).
    #[default]
    Kurbo,
    /// visioncortex, the fitting behind vtracer.
    VisionCortex,
}

/// "Fix thin features": off, or on with the smallest width in mm.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ThinFix {
    Off,
    MinWidth(f64),
}

/// What a run starts from.
#[derive(Debug, Clone)]
pub enum Source {
    Image(RgbaImage),
    /// A finished colour SVG (SPEC "SVG import").
    Svg(Vec<u8>),
}

/// One run: the image or SVG, the settings the CLI exposes, and the edits.
#[derive(Debug, Clone)]
pub struct Job {
    pub source: Source,
    /// `None`: 8 for an image, every visible fill (up to 16) for an SVG.
    pub output_colours: Option<u8>,
    /// B in mm; 0 means no base.
    pub base: f64,
    /// C in mm.
    pub layer: f64,
    /// The art's width in mm.
    pub size_x: f64,
    pub thin_fix: ThinFix,
    pub edits: EditLog,
    pub fitter: Fitter,
}

impl Job {
    /// The SPEC defaults for `image`.
    pub fn new(image: RgbaImage) -> Self {
        Self::of(Source::Image(image))
    }

    /// The SPEC defaults for an SVG file.
    pub fn svg(svg: Vec<u8>) -> Self {
        Self::of(Source::Svg(svg))
    }

    fn of(source: Source) -> Self {
        Self {
            source,
            output_colours: None,
            base: 3.4,
            layer: 1.0,
            size_x: 100.0,
            thin_fix: ThinFix::MinWidth(0.25),
            edits: EditLog::new(),
            fitter: Fitter::default(),
        }
    }

    fn settings(&self, scale: PrintScale, fills: usize) -> Result<Settings> {
        let mut settings = Settings::with_defaults(scale);
        let count = self.output_colours.unwrap_or(match self.source {
            Source::Image(_) => 8,
            Source::Svg(_) => fills.clamp(1, 16) as u8,
        });
        settings.advanced.output_colours = OutputColourTarget::new(count)?;
        settings.base_height = LayerHeight::optional(Mm(self.base))?;
        settings.colour_height = LayerHeight::new(Mm(self.layer))?;
        settings.min_feature = match self.thin_fix {
            ThinFix::Off => None,
            ThinFix::MinWidth(w) => Some(MinFeatureWidth::new(Mm(w))?),
        };
        Ok(settings)
    }

    /// A wired pipeline with the image, edits and settings set. The scale
    /// comes from the art's width once the image is loaded.
    pub fn pipeline(&self) -> Result<Pipeline> {
        if !(self.size_x.is_finite() && self.size_x > 0.0) {
            return Err(Error::InvalidInput(format!(
                "the X size must be above 0 mm, got {}",
                self.size_x
            )));
        }
        let mut pipeline = wiring::pipeline(self.fitter)?;
        match &self.source {
            Source::Image(image) => pipeline.set_image(image.clone()),
            Source::Svg(svg) => pipeline.set_svg(svg.clone()),
        }
        pipeline.set_edits(self.edits.clone());
        pipeline.set_settings(self.settings(PrintScale::new(MmPerPx(1.0))?, 0)?);
        let width = pipeline.bounds()?.width;
        let fills = match self.source {
            Source::Image(_) => 0,
            Source::Svg(_) => pipeline.vector_art()?.fills.len(),
        };
        let scale = PrintScale::new(MmPerPx(self.size_x / f64::from(width)))?;
        pipeline.set_settings(self.settings(scale, fills)?);
        Ok(pipeline)
    }
}
