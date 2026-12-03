use step_studio_domain::{BorderMap, ColourMapping, Detection, Paint, Result, VectorArt};

/// The brightest channel value still read as black. A fill whose red, green
/// and blue are all at most this (`#202020` and darker) is pure black, so
/// near-black tones a vectoriser leaves don't become colours of their own
/// (SPEC "Pipeline", step 3).
pub const NEAR_BLACK_MAX: u8 = 0x20;

/// Fills at most this far apart (ΔE), directly or through a chain of
/// fills, are one detected colour (SPEC "Pipeline", step 3).
pub const SAME_COLOUR_MAX: f64 = 2.5;

/// The vector stages (SPEC "Pipeline", steps 3 and 5).
///
/// # Contract
/// Every method is deterministic.
///
/// - **Near black:** a fill whose red, green and blue are all at most
///   [`NEAR_BLACK_MAX`] counts as exactly black (OKLab 0, 0, 0).
/// - **Groups:** fills whose colours (after the near-black rule) are within
///   [`SAME_COLOUR_MAX`] ΔE of each other, directly or through a chain of
///   fills, form one group, whether or not their faces touch. Groups are
///   numbered in the order of their first fill.
/// - **`rasterize`:**
///   - The detected label map has one cell per source pixel: the art's
///     width and height rounded up, upscale 1. A cell whose centre lies in a
///     face takes the group of the face's fill as its label; every other
///     cell is outside.
///   - The palette has one detected colour per group, in group order: the
///     mean of its fills in OKLab, weighted by their faces' area, with its
///     cell count (at least 1, so even a group too small to cover a cell
///     centre keeps a weight).
/// - **`recolour`:**
///   - Each face takes the target of its fill's group in `mapping`.
///   - Then, in order, each paint recolours the face under its point and
///     every face joined to it, through borders, by faces of that same
///     colour. A paint whose point is on no face does nothing.
///   - Then neighbouring faces of one colour merge, and the borders between
///     them go. The result keeps the `BorderTracer`'s rules for borders,
///     loops and sharing, with output colours as labels. Each face is a
///     whole connected area of one colour.
///   - The geometry doesn't change: every border is a whole input border,
///     or several joined end to end.
pub trait VectorStages {
    fn rasterize(&self, art: &VectorArt) -> Result<Detection>;
    fn recolour(
        &self,
        art: &VectorArt,
        mapping: &ColourMapping,
        paints: &[Paint],
    ) -> Result<BorderMap>;
}
