//! The acrylic applet's stages (`specs/acrylic-flat-to-paint.md`): read
//! and flatten an SVG and detect its colours as flat art does, refuse it
//! for a gap in a line that encloses outside, then read each detected
//! colour as lines or base, then make the model the exporters take.
//! [`AcrylicPipeline`] chains and caches them.

mod builder;
pub mod colours;
pub mod gaps;
pub mod model;
mod pipeline;

pub use builder::AcrylicPipelineBuilder;
pub use pipeline::AcrylicPipeline;

#[cfg(test)]
mod tests;
