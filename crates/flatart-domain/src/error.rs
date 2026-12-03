use std::fmt;

/// The single error type every crate maps its own errors into.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum Error {
    #[error("invalid input: {0}")]
    InvalidInput(String),
    /// A constructor rejected a value, so the type can't hold it.
    #[error("invalid {what}: {reason}")]
    InvalidValue { what: &'static str, reason: String },
    /// A pipeline stage has no adapter wired in yet.
    #[error("{0} is not implemented yet")]
    NotImplemented(Stage),
    /// The pipeline was asked for a result before it had this input.
    #[error("missing input: {0}")]
    MissingInput(&'static str),
    /// An adapter failed while running a stage.
    #[error("{stage} failed: {message}")]
    StageFailed { stage: Stage, message: String },
    #[error("unknown exporter: {0}")]
    UnknownExporter(String),
}

pub type Result<T> = std::result::Result<T, Error>;

/// The pipeline stages, numbered as in SPEC "Pipeline", then the pixel
/// stages kept for brightness tracing (SPEC "Crates").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stage {
    /// Reading the SVG's shapes.
    ReadShapes,
    /// Keeping the visible parts as a shared-border map.
    FlattenShapes,
    DetectColours,
    MapColours,
    /// Giving faces their output colours, then the paints.
    Recolour,
    /// Painting the label map the editor shows.
    Paint,
    Mesh,
    Export,
    /// Pixel stage: reading an image.
    Load,
    /// Pixel stage: merging speckles.
    CleanUp,
    /// Pixel stage: upscaling and thin features.
    Printability,
    /// Pixel stage: tracing a label map's borders.
    Trace,
}

impl fmt::Display for Stage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::ReadShapes => "1. read",
            Self::FlattenShapes => "2. flatten",
            Self::DetectColours => "3. detect colours",
            Self::MapColours => "4. map colours",
            Self::Recolour => "5. recolour",
            Self::Paint => "5. region painting",
            Self::Mesh => "6. build mesh",
            Self::Export => "7. export",
            Self::Load => "image load",
            Self::CleanUp => "image clean-up",
            Self::Printability => "image printability",
            Self::Trace => "border tracing",
        };
        f.write_str(name)
    }
}
