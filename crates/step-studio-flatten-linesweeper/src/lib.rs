//! `ShapeFlattener` with linesweeper.
//!
//! 1. **Input:** every contour of every shape and clip goes into one
//!    linesweeper `Topology`, tagged with its area, so each piece of the
//!    result knows every area's winding number on both of its sides.
//! 2. **Labels:** each side shows the fill of the topmost shape whose area
//!    and clips contain it.
//! 3. **Faces:** the pieces between different fills form a planar graph,
//!    whose faces are found by walking it. Slivers join a neighbour.
//! 4. **Borders:** runs of pieces between junctions become borders, and
//!    each face's walks become loops of borders. Curves shorter than the
//!    sliver width fold into a neighbour.

mod build;
mod graph;
mod input;
mod windings;

use step_studio_domain::settings::FlattenSettings;
use step_studio_domain::{Error, FilledShapes, Result, Stage, VectorArt};
use step_studio_ports::ShapeFlattener;

/// Flattens with linesweeper's sweep-line topology.
#[derive(Debug, Clone, Copy, Default)]
pub struct LinesweeperFlattener;

pub(crate) fn failed(message: impl Into<String>) -> Error {
    Error::StageFailed {
        stage: Stage::FlattenShapes,
        message: message.into(),
    }
}

impl ShapeFlattener for LinesweeperFlattener {
    fn flatten(&self, shapes: &FilledShapes, settings: &FlattenSettings) -> Result<VectorArt> {
        let input = input::Input::of(shapes);
        let mut graph = graph::Graph::of(&input, settings.tolerance.0)?;
        graph.merge_slivers(settings.sliver.0)?;
        build::vector_art(shapes, &input, &graph, settings.sliver.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conforms() {
        step_studio_ports::testkit::shape_flattener::run(&LinesweeperFlattener);
    }
}

#[cfg(test)]
mod probe {
    use super::*;
    use step_studio_domain::{Area, Contour, CubicBezier, FillRule, FilledShape, Px, PxPoint, Rgb};
    use step_studio_ports::testkit::shape_flattener::rect;

    fn circle(cx: f64, cy: f64, r: f64) -> Contour {
        let k = 0.552_284_75 * r;
        let p = PxPoint::new;
        let c = |a: PxPoint, b: PxPoint, c2: PxPoint, d: PxPoint| CubicBezier {
            from: a,
            ctrl1: b,
            ctrl2: c2,
            to: d,
        };
        Contour::new(vec![
            c(
                p(cx + r, cy),
                p(cx + r, cy + k),
                p(cx + k, cy + r),
                p(cx, cy + r),
            ),
            c(
                p(cx, cy + r),
                p(cx - k, cy + r),
                p(cx - r, cy + k),
                p(cx - r, cy),
            ),
            c(
                p(cx - r, cy),
                p(cx - r, cy - k),
                p(cx - k, cy - r),
                p(cx, cy - r),
            ),
            c(
                p(cx, cy - r),
                p(cx + k, cy - r),
                p(cx + r, cy - k),
                p(cx + r, cy),
            ),
        ])
        .unwrap()
    }

    fn shape(fill: u8, c: Contour) -> FilledShape {
        FilledShape {
            fill: Rgb {
                r: fill,
                g: 0,
                b: 0,
            },
            area: Area {
                contours: vec![c],
                rule: FillRule::NonZero,
            },
            clips: vec![],
        }
    }

    #[test]
    fn circles() {
        let cases = vec![
            (
                "circle on square",
                vec![
                    shape(1, rect(0.0, 0.0, 20.0, 20.0)),
                    shape(2, circle(10.0, 10.0, 5.0)),
                ],
            ),
            (
                "two circles",
                vec![
                    shape(1, circle(10.0, 10.0, 5.0)),
                    shape(2, circle(14.0, 10.0, 5.0)),
                ],
            ),
            (
                "touching circles",
                vec![
                    shape(1, circle(10.0, 10.0, 5.0)),
                    shape(2, circle(20.0, 10.0, 5.0)),
                ],
            ),
        ];
        for (name, shapes) in cases {
            eprintln!("{name}");
            let art = FilledShapes {
                width: Px(40.0),
                height: Px(40.0),
                shapes,
            };
            let result = LinesweeperFlattener.flatten(&art, &FlattenSettings::SVG);
            match result {
                Ok(a) => step_studio_ports::testkit::shape_flattener::check(
                    &a,
                    &FlattenSettings::SVG,
                    name,
                ),
                Err(e) => panic!("{name}: {e}"),
            }
        }
    }
}
