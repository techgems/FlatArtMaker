use flatart_domain::{BorderMap, ColourMapping, Detection, Paint, Result, VectorArt};

/// The vector stages of SVG import (SPEC "SVG import", steps 3 and 5).
///
/// # Contract
/// Every method is deterministic.
///
/// - **`rasterize`:**
///   - The detected label map has one cell per source pixel: the art's
///     width and height rounded up, upscale 1. A cell whose centre lies in a
///     face takes the face's fill as its label; every other cell is
///     outside.
///   - The palette has one detected colour per fill, in fill order: the
///     fill in OKLab, with its cell count (at least 1, so even a fill too
///     small to cover a cell centre keeps a weight).
/// - **`recolour`:**
///   - Each face takes its fill's target in `mapping`.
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
