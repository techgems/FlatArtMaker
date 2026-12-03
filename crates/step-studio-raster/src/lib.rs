//! [`RasterStages`](step_studio_ports::RasterStages) implementation: the pixel
//! stages on a label map.
//!
//! Flat art wires only `paint` (the editor's label map of an SVG). The other
//! stages are kept, compiled and tested, for the acrylic applet's brightness
//! tracing (`specs/acrylic-flat-to-paint.md`, "From an image"); no wiring
//! calls them yet.
//!
//! - `load`: marks outside pixels and finds the art bounds.
//! - `clean_up`: speckle merging.
//! - `paint`: flood-fills each painted area.
//! - `printability`: upscaling, then `thin` (the thin-feature fix).
//! - `grid`: cell neighbours and connected areas, shared by the stages.

mod clean_up;
mod grid;
mod load;
mod paint;
mod printability;
mod stages;
mod thin;

pub use stages::PixelStages;

#[cfg(test)]
mod tests;
