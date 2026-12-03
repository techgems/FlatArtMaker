//! [`CurveFitter`](step_studio_ports::CurveFitter) adapter: fits cubic Béziers
//! to a polyline with visioncortex, the curve fitting behind vtracer.
//!
//! Kept for the acrylic applet's brightness tracing
//! (`specs/acrylic-flat-to-paint.md`, "From an image"). Flat art takes SVG
//! only, so no wiring uses this crate yet.
//!
//! - `fitter`: the adapter. Corner splitting, the checks and the
//!   fit-or-split loop come from `step-studio-fit-support`.
//! - `vc_fit`: fits one corner-free run with visioncortex.
//!
//! `visioncortex` is a private detail of this crate.

mod fitter;
mod vc_fit;

pub use fitter::VisionCortexFitter;

#[cfg(test)]
mod tests;
