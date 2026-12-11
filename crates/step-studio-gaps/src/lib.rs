//! [`GapFinder`] implementation: gaps in lines that enclose outside, found
//! by a morphological closing on the label map
//! (`specs/acrylic-flat-to-paint.md`, "From an SVG" → "Gaps").
//!
//! - `grid`: the map, padded with outside so the exterior is one area.
//! - `closing`: which outside cells the grown solid covers.
//! - `find`: the areas cut off by covering, and where each opening is.

mod closing;
mod find;
mod grid;

use step_studio_domain::{Gap, GapSettings, LabelMap, Result};
use step_studio_ports::GapFinder;

/// The gap finder, with no third-party code.
#[derive(Debug, Clone, Copy, Default)]
pub struct ClosingGapFinder;

impl GapFinder for ClosingGapFinder {
    fn find(&self, labels: &LabelMap, settings: &GapSettings) -> Result<Vec<Gap>> {
        Ok(find::gaps(labels, settings))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conforms() {
        step_studio_ports::testkit::gap_finder::run(&ClosingGapFinder);
    }
}
