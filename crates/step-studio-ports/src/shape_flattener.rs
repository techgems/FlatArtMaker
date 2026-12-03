use step_studio_domain::settings::FlattenSettings;
use step_studio_domain::{FilledShapes, Result, VectorArt};

/// Keeps only what an SVG shows, as a shared-border map labelled by fill
/// (SPEC "Pipeline", step 2).
///
/// # Contract
/// - **Visible only:** a point shows the topmost shape whose area contains
///   it (under the area's fill rule) and whose every clip contains it (a
///   clip contains a point when any of its areas does). Covered and
///   clipped-away parts leave nothing.
/// - **Fills:** `fills` lists each distinct fill that shows, once, in the
///   order of the first shape showing it. Border labels and face colours
///   are indices into it.
/// - **Structure:** `borders` keeps the `BorderTracer`'s rules for borders,
///   loops and sharing: `left != right`, open borders start and end exactly
///   at their junctions, closed borders close, borders only meet at their
///   ends, every loop is closed, and a border is used by exactly one loop of
///   each non-outside label on its sides. `width` and `height` are the
///   shapes'.
/// - **Merged:** a face is a whole connected area of one fill, even where
///   it's made of several shapes.
/// - **Shape:** curves follow the visible outlines within
///   `settings.tolerance`, except where a sliver was merged.
/// - **No slivers:** no face is thinner than `settings.sliver` (twice its
///   area over its perimeter), and neither is any part of a face pinched
///   off at a junction (each stretch of a loop between two visits to one
///   junction). A thinner part joins the neighbour it shares
///   the most border with, which may be the outside. So shapes whose shared
///   edges are slightly apart, as in most exports, leave no gaps or slivers.
/// - **No specks:** each curve of a border is at least `settings.sliver`
///   long along its control points, unless it's the border's only curve.
///   Where shapes share an edge, cutting it can leave specks, and one that
///   runs backwards is a spike of no width, which no mesh can fill.
/// - **Nothing visible:** fails with `Error::InvalidInput`.
/// - **Deterministic.**
pub trait ShapeFlattener {
    fn flatten(&self, shapes: &FilledShapes, settings: &FlattenSettings) -> Result<VectorArt>;
}
