//! Vector art from an imported SVG (SPEC "SVG import"), in image space.

use crate::{BorderMap, CubicBezier, Error, Px, Result, Rgb};

/// Which points an area's contours enclose (SVG `fill-rule` / `clip-rule`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FillRule {
    /// Inside where the contours wind round the point any number of times.
    NonZero,
    /// Inside where a ray from the point crosses the contours an odd number of times.
    EvenOdd,
}

/// A closed outline: curves joined end to end, the last ending where the first starts.
#[derive(Debug, Clone, PartialEq, Hash)]
pub struct Contour {
    curves: Vec<CubicBezier>,
}

impl Contour {
    /// Fails when `curves` is empty, has a break, or doesn't close.
    pub fn new(curves: Vec<CubicBezier>) -> Result<Self> {
        let invalid = |reason: &str| Error::InvalidValue {
            what: "contour",
            reason: reason.to_owned(),
        };
        let (Some(first), Some(last)) = (curves.first(), curves.last()) else {
            return Err(invalid("it has no curves"));
        };
        if first.from != last.to {
            return Err(invalid("it doesn't close"));
        }
        if curves.windows(2).any(|pair| pair[0].to != pair[1].from) {
            return Err(invalid("its curves aren't joined end to end"));
        }
        Ok(Self { curves })
    }

    pub fn curves(&self) -> &[CubicBezier] {
        &self.curves
    }
}

/// The points some contours enclose under a fill rule.
#[derive(Debug, Clone, PartialEq, Hash)]
pub struct Area {
    pub contours: Vec<Contour>,
    pub rule: FillRule,
}

/// A clip: the union of its areas. What it clips shows only inside it.
#[derive(Debug, Clone, PartialEq, Hash)]
pub struct Clip {
    pub areas: Vec<Area>,
}

/// One filled shape as drawn: it shows inside `area` and inside every clip.
#[derive(Debug, Clone, PartialEq, Hash)]
pub struct FilledShape {
    pub fill: Rgb,
    pub area: Area,
    pub clips: Vec<Clip>,
}

/// An SVG's filled shapes in paint order (later shapes are drawn on top),
/// in image space: `width` × `height` source pixels.
#[derive(Debug, Clone, PartialEq, Hash)]
pub struct FilledShapes {
    pub width: Px,
    pub height: Px,
    pub shapes: Vec<FilledShape>,
}

/// The visible parts of an SVG as a shared-border map.
///
/// Labels are fill indices: a border side `Label(n)`, and a face colour
/// `OutputColourId(n)`, mean `fills[n]`. `VectorStages::recolour` turns
/// them into output colours.
#[derive(Debug, Clone, PartialEq, Hash)]
pub struct VectorArt {
    /// The distinct visible fills, each used by at least one face.
    pub fills: Vec<Rgb>,
    pub borders: BorderMap,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PxPoint;

    fn line(x0: f64, y0: f64, x1: f64, y1: f64) -> CubicBezier {
        CubicBezier::line(PxPoint::new(x0, y0), PxPoint::new(x1, y1))
    }

    #[test]
    fn a_contour_must_be_closed_and_joined() {
        let triangle = vec![
            line(0.0, 0.0, 1.0, 0.0),
            line(1.0, 0.0, 0.0, 1.0),
            line(0.0, 1.0, 0.0, 0.0),
        ];
        assert!(Contour::new(triangle.clone()).is_ok());
        assert!(Contour::new(triangle[..2].to_vec()).is_err());
        assert!(Contour::new(vec![]).is_err());
        let broken = vec![triangle[0], triangle[2], triangle[1]];
        assert!(Contour::new(broken).is_err());
    }
}
