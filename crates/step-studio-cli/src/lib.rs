//! The native wiring: the only place (with the WASM wiring) that names the
//! concrete adapters.
//!
//! - `wiring`: builds each applet's pipeline with every adapter it uses.
//! - `job`: what to make in flat art, and a pipeline set up for it.
//! - `acrylic_job`: the same for the acrylic applet.
//! - `png_image`: reads a PNG into an `RgbaImage`. Flat art takes SVG only
//!   and never calls it; it's kept for the acrylic applet's image input.
//!
//! `main.rs` parses the command line and writes the files.

mod acrylic_job;
mod job;
mod png_image;
mod wiring;

pub use acrylic_job::{AcrylicJob, hex, parse_hex};
pub use job::{Job, Slicer};
pub use png_image::read_png;
pub use wiring::{acrylic_pipeline, pipeline};

pub use step_studio_pipelines::{AcrylicPipeline, FlatArtPipeline};
