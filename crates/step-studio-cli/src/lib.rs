//! The native wiring: the only place (with the WASM wiring) that names the
//! concrete adapters.
//!
//! - `wiring`: builds a [`FlatArtPipeline`] with every adapter flat art uses.
//! - `job`: what to make, and a pipeline set up for it.
//! - `png_image`: reads a PNG into an `RgbaImage`. Flat art takes SVG only
//!   and never calls it; it's kept for the acrylic applet's image input.
//!
//! `main.rs` parses the command line and writes the files.

mod job;
mod png_image;
mod wiring;

pub use job::{Job, Slicer};
pub use png_image::read_png;
pub use wiring::pipeline;

pub use step_studio_pipelines::FlatArtPipeline;
