//! The flat-art applet's pipeline (`specs/flat-art.md`, "Pipeline"): read
//! and flatten an SVG, detect and map its colours, recolour and paint,
//! build the mesh, export.
//!
//! [`FlatArtPipeline`] is built through [`FlatArtPipelineBuilder`], which a
//! wiring crate fills with adapters.

mod builder;
mod pipeline;

pub use builder::FlatArtPipelineBuilder;
pub use pipeline::FlatArtPipeline;

#[cfg(test)]
mod tests;
