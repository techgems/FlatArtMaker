//! The acrylic applet's stages (`specs/acrylic-flat-to-paint.md`): read
//! and flatten an SVG and detect its colours as flat art does, refuse it
//! for a gap in a line that encloses outside, then read each detected
//! colour as lines or base, then make the model the exporters take.
//!
//! Only these stages are here so far; the pipeline that caches and runs
//! every stage comes with the engine wiring.

pub mod colours;
pub mod gaps;
pub mod model;
