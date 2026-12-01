//! The in-house vector stages of SVG import (SPEC "SVG import", steps 3
//! and 5): rasterise a flattened SVG for the colour editor, and recolour
//! its faces by the mapping and paints.

mod geometry;
mod groups;
mod oklab;
mod rasterize;
mod recolour;

use flatart_domain::{BorderMap, ColourMapping, Detection, Paint, Result, VectorArt};
use flatart_ports::VectorStages;

/// The vector stages, with no third-party code.
#[derive(Debug, Clone, Copy, Default)]
pub struct InHouseVectorStages;

impl VectorStages for InHouseVectorStages {
    fn rasterize(&self, art: &VectorArt) -> Result<Detection> {
        rasterize::rasterize(art)
    }

    fn recolour(
        &self,
        art: &VectorArt,
        mapping: &ColourMapping,
        paints: &[Paint],
    ) -> Result<BorderMap> {
        recolour::recolour(art, mapping, paints)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conforms() {
        flatart_ports::testkit::vector_stages::run(&InHouseVectorStages);
    }
}
