//! Every applet's pipeline: each runs its own stages through port traits
//! and caches each result.
//!
//! **One pipeline type per applet, named for it**: [`FlatArtPipeline`] and
//! [`AcrylicPipeline`], one more per applet as they arrive. An applet never gets a mode
//! flag on another applet's pipeline: the flows diverge early, so a shared
//! type would be mostly branching.
//!
//! What is shared is **mechanism, not flow**. The stage cache and the
//! thumbnail builder live here, at the crate root, with everything else
//! every applet needs. The list of stages belongs to the applet's own
//! module.
//!
//! Every pipeline takes its adapters as `Box<dyn Trait>` from a wiring
//! crate, through its own builder, and never names a concrete adapter.

pub mod acrylic;
mod cache;
pub mod flat_art;
mod thumbnail;

pub use acrylic::{AcrylicPipeline, AcrylicPipelineBuilder};
pub use flat_art::{FlatArtPipeline, FlatArtPipelineBuilder};

use step_studio_domain::EngineInfo;

/// The longest side of the thumbnail embedded in exports, in pixels. Every
/// wiring crate uses it, so the same project gives the same file anywhere.
pub const THUMBNAIL_SIDE: u32 = 256;

/// Describes the engine build.
pub fn engine_info() -> EngineInfo {
    EngineInfo {
        version: env!("CARGO_PKG_VERSION"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn engine_info_reports_the_crate_version() {
        assert_eq!(engine_info().version, env!("CARGO_PKG_VERSION"));
    }
}
