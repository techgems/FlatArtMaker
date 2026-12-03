use step_studio_domain::settings::ReadSettings;
use step_studio_domain::{FilledShapes, Result};

/// Reads an SVG's filled shapes (SPEC "Pipeline", step 1).
///
/// # Contract
/// - **Image space:** the SVG is scaled uniformly so the longer side of its
///   size (its `viewBox`, or its width and height) is
///   `settings.longest_side`. Origin top-left, y down. `width` and `height`
///   are the scaled size.
/// - **Paint order:** shapes come in drawing order, later ones on top.
/// - **Resolved:** transforms, groups, `<use>`, CSS and inherited styles are
///   applied, and basic shapes become contours. A shape with no `fill`
///   attribute is black, as SVG says.
/// - **Strokes:** a solid stroke becomes a shape of its own, filled with the
///   stroke's colour under `NonZero`, drawn where the SVG draws the stroke.
/// - **Clips:** a clip path becomes a `Clip` on every shape it applies to, in
///   image space. Nested clip paths are separate `Clip`s. Every shape's
///   first clip is the SVG's own area, from (0, 0) to (`width`, `height`):
///   nothing outside it shows.
/// - **Hidden content leaves no shape:** `display="none"`,
///   `visibility="hidden"`, opacity 0, and `fill="none"` without a stroke.
///   Covered shapes are kept: hiding them is the flattener's job.
/// - **Refused:** text, gradients, patterns, embedded images, masks,
///   filters and partial opacity fail with `Error::InvalidInput` naming what
///   was found. So does a file that isn't SVG.
/// - **No I/O:** nothing the file refers to is loaded.
/// - **Deterministic.**
pub trait ShapeReader {
    fn read(&self, svg: &[u8], settings: &ReadSettings) -> Result<FilledShapes>;
}
