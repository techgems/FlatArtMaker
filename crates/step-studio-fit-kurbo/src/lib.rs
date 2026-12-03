//! [`CurveFitter`](step_studio_ports::CurveFitter) adapter: fits cubic Béziers
//! to a polyline with kurbo.
//!
//! Kept for the acrylic applet's brightness tracing
//! (`specs/acrylic-flat-to-paint.md`, "From an image"). Flat art takes SVG
//! only, so no wiring uses this crate yet.
//!
//! - `fitter`: the adapter. Corner splitting, the checks and the
//!   fit-or-split loop come from `step-studio-fit-support`.
//! - `kurbo_fit`: fits one corner-free run with kurbo.
//!
//! `kurbo` is a private detail of this crate.

mod fitter;
mod kurbo_fit;

pub use fitter::KurboFitter;

#[cfg(test)]
mod tests;
