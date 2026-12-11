use step_studio_domain::{Gap, GapSettings, LabelMap, Result};

/// Finds gaps in the lines' outline (`specs/acrylic-flat-to-paint.md`,
/// "From an SVG" → "Gaps"): openings up to a width, with an outside area
/// deep behind them that the base would leave out.
///
/// # Contract
/// Sizes in `settings` are in source pixels; the map has `upscale` cells
/// per source pixel in each direction.
/// - **Solid and outside:** a cell is solid when it isn't
///   `Label::OUTSIDE`, whatever its label. Everything beyond the map is
///   outside.
/// - **Exterior:** the outside connected, through edge-adjacent outside
///   cells, to beyond the map. Outside that the solid encloses as drawn is
///   not exterior and never a gap.
/// - **Closing:** an outside cell is *covered* when its centre lies within
///   `settings.width / 2` plus half a cell of a solid cell's centre.
///   Openings up to `settings.width` wide are covered right across (give
///   or take a cell, from sampling); wider ones are not.
/// - **Cut off:** exterior cells no longer connected to beyond the map
///   once covered cells count as solid.
/// - **Behind a gap:** cut-off cells farther than `settings.width` from the
///   exterior left after closing, counted in edge steps through exterior
///   cells. Nearer ones are the opening itself, or a notch or bay the
///   closing filled in. Each edge-connected area of them is one [`Gap`]
///   when its area is at least `settings.min_behind`; smaller ones are
///   ignored. `behind` is that area in square source pixels.
/// - **Where:** `at` is the mean centre, in source pixels from the map's
///   top left, of the outside cells in the map nearest the area (in edge
///   steps through exterior that closing cut off) that touch the exterior
///   left after closing or the map's edge: the outer end of the opening.
/// - **Order:** by `at.y`, then `at.x`.
/// - **Deterministic.**
pub trait GapFinder {
    fn find(&self, labels: &LabelMap, settings: &GapSettings) -> Result<Vec<Gap>>;
}
