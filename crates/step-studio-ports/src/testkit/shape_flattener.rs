//! Conformance suite for [`ShapeFlattener`].

use super::{border_map, ok};
use crate::ShapeFlattener;
use std::collections::BTreeMap;
use step_studio_domain::settings::FlattenSettings;
use step_studio_domain::{
    Area, BorderEnds, BorderMap, Clip, Contour, CubicBezier, Error, FillRule, FilledShape,
    FilledShapes, Label, Loop, Px, PxPoint, Rgb, VectorArt,
};

const RED: Rgb = Rgb { r: 255, g: 0, b: 0 };
const GREEN: Rgb = Rgb { r: 0, g: 255, b: 0 };
const BLUE: Rgb = Rgb { r: 0, g: 0, b: 255 };

/// Areas are compared to this, in square pixels.
const AREA_CLOSE: f64 = 0.05;

/// The rectangle from (`x0`, `y0`) to (`x1`, `y1`), run clockwise on screen.
pub fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Contour {
    let p = PxPoint::new;
    let corners = [p(x0, y0), p(x1, y0), p(x1, y1), p(x0, y1)];
    let curves = (0..4)
        .map(|i| CubicBezier::line(corners[i], corners[(i + 1) % 4]))
        .collect();
    Contour::new(curves).expect("a rectangle is a closed contour")
}

fn area(contours: Vec<Contour>, rule: FillRule) -> Area {
    Area { contours, rule }
}

fn filled(fill: Rgb, contour: Contour) -> FilledShape {
    FilledShape {
        fill,
        area: area(vec![contour], FillRule::NonZero),
        clips: vec![],
    }
}

fn art(shapes: Vec<FilledShape>) -> FilledShapes {
    FilledShapes {
        width: Px(20.0),
        height: Px(20.0),
        shapes,
    }
}

/// A case: its name, its shapes, and the fills that show, each with its
/// face count and total area.
type Case = (&'static str, FilledShapes, Vec<(Rgb, usize, f64)>);

fn cases() -> Vec<Case> {
    let clipped = |fill, contour, clip| FilledShape {
        clips: vec![Clip {
            areas: vec![area(vec![clip], FillRule::NonZero)],
        }],
        ..filled(fill, contour)
    };
    vec![
        (
            "one square",
            art(vec![filled(RED, rect(0.0, 0.0, 10.0, 10.0))]),
            vec![(RED, 1, 100.0)],
        ),
        (
            "later shapes cover earlier ones",
            art(vec![
                filled(RED, rect(0.0, 0.0, 10.0, 10.0)),
                filled(BLUE, rect(5.0, 5.0, 15.0, 15.0)),
            ]),
            vec![(RED, 1, 75.0), (BLUE, 1, 100.0)],
        ),
        (
            "a covered shape leaves nothing",
            art(vec![
                filled(GREEN, rect(2.0, 2.0, 8.0, 8.0)),
                filled(BLUE, rect(0.0, 0.0, 10.0, 10.0)),
            ]),
            vec![(BLUE, 1, 100.0)],
        ),
        (
            "a clipped-away shape leaves nothing",
            art(vec![
                clipped(
                    GREEN,
                    rect(0.0, 0.0, 5.0, 5.0),
                    rect(12.0, 12.0, 15.0, 15.0),
                ),
                filled(BLUE, rect(6.0, 6.0, 10.0, 10.0)),
            ]),
            vec![(BLUE, 1, 16.0)],
        ),
        (
            "a clip keeps the part inside it",
            art(vec![clipped(
                RED,
                rect(0.0, 0.0, 10.0, 10.0),
                rect(0.0, 0.0, 5.0, 20.0),
            )]),
            vec![(RED, 1, 50.0)],
        ),
        (
            "touching shapes of one fill merge",
            art(vec![
                filled(RED, rect(0.0, 0.0, 5.0, 10.0)),
                filled(RED, rect(5.0, 0.0, 10.0, 10.0)),
            ]),
            vec![(RED, 1, 100.0)],
        ),
        (
            "neighbours slightly apart share one border",
            art(vec![
                filled(RED, rect(0.0, 0.0, 5.0, 10.0)),
                filled(BLUE, rect(5.002, 0.0, 10.0, 10.0)),
                filled(GREEN, rect(0.0, 9.999, 10.0, 15.0)),
            ]),
            vec![(RED, 1, 50.0), (BLUE, 1, 50.0), (GREEN, 1, 50.0)],
        ),
        (
            "even-odd makes a hole",
            art(vec![FilledShape {
                fill: RED,
                area: area(
                    vec![rect(0.0, 0.0, 10.0, 10.0), rect(3.0, 3.0, 7.0, 7.0)],
                    FillRule::EvenOdd,
                ),
                clips: vec![],
            }]),
            vec![(RED, 1, 84.0)],
        ),
        (
            "non-zero fills the same contours",
            art(vec![FilledShape {
                fill: RED,
                area: area(
                    vec![rect(0.0, 0.0, 10.0, 10.0), rect(3.0, 3.0, 7.0, 7.0)],
                    FillRule::NonZero,
                ),
                clips: vec![],
            }]),
            vec![(RED, 1, 100.0)],
        ),
        (
            "an island inside another fill",
            art(vec![
                filled(RED, rect(0.0, 0.0, 10.0, 10.0)),
                filled(BLUE, rect(3.0, 3.0, 7.0, 7.0)),
            ]),
            vec![(RED, 1, 84.0), (BLUE, 1, 16.0)],
        ),
    ]
}

/// Runs every check on `flattener`.
pub fn run(flattener: &dyn ShapeFlattener) {
    let settings = FlattenSettings::SVG;
    for (case, shapes, expected) in cases() {
        let art = ok(flattener.flatten(&shapes, &settings), case);
        check(&art, &settings, case);
        let fills: Vec<Rgb> = expected.iter().map(|e| e.0).collect();
        assert_eq!(art.fills, fills, "{case}: the fills that show, in order");
        for (n, &(fill, faces, total)) in expected.iter().enumerate() {
            let mine: Vec<_> = art
                .borders
                .faces
                .iter()
                .filter(|f| usize::from(f.colour.0) == n)
                .collect();
            assert_eq!(mine.len(), faces, "{case}: faces of {fill:?}");
            let got: f64 = mine
                .iter()
                .map(|f| border_map::face_area(&art.borders, f))
                .sum();
            assert!(
                (got - total).abs() < AREA_CLOSE,
                "{case}: {fill:?} covers {got}, expected {total}"
            );
        }
        let again = ok(flattener.flatten(&shapes, &settings), case);
        assert_eq!(art, again, "{case}: not deterministic");
    }

    let case = "nothing visible";
    let hidden = art(vec![FilledShape {
        clips: vec![Clip { areas: vec![] }],
        ..filled(RED, rect(0.0, 0.0, 10.0, 10.0))
    }]);
    let result = flattener.flatten(&hidden, &settings);
    assert!(
        matches!(result, Err(Error::InvalidInput(_))),
        "{case}: must fail with InvalidInput, got {result:?}"
    );
}

/// Each stretch of a loop between two visits to one junction.
fn lobes(map: &BorderMap, lp: &Loop) -> Vec<Loop> {
    let n = lp.steps.len();
    let mut visits: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
    for (i, step) in lp.steps.iter().enumerate() {
        if let Some(BorderEnds::Open { start, end }) = map.border(step.border).map(|b| b.ends) {
            let at = if step.reversed { end } else { start };
            visits.entry(at.0).or_default().push(i);
        }
    }
    let mut lobes = Vec::new();
    for at in visits.values().filter(|v| v.len() > 1) {
        for (k, &from) in at.iter().enumerate() {
            let to = at[(k + 1) % at.len()];
            let steps = (0..(to + n - from) % n)
                .map(|i| lp.steps[(from + i) % n])
                .collect();
            lobes.push(Loop { steps });
        }
    }
    lobes
}

/// Checks one flattened art against the contract's structural rules.
pub fn check(art: &VectorArt, settings: &FlattenSettings, case: &str) {
    border_map::check(&art.borders, case);
    let n = art.fills.len();
    for (i, border) in art.borders.borders.iter().enumerate() {
        for side in [border.left, border.right] {
            assert!(
                side.is_outside() || usize::from(side.0) < n,
                "{case}: border {i} has label {}, but there are {n} fills",
                side.0
            );
        }
        if border.curve.len() > 1 {
            for c in &border.curve {
                let [a, b, c, d] = [c.from, c.ctrl1, c.ctrl2, c.to].map(super::geometry::px);
                let dist = super::geometry::dist;
                let span = dist(a, b) + dist(b, c) + dist(c, d);
                assert!(
                    span >= settings.sliver.0,
                    "{case}: border {i} has a speck of a curve ({span} px long)"
                );
            }
        }
    }
    for (f, face) in art.borders.faces.iter().enumerate() {
        assert!(
            usize::from(face.colour.0) < n,
            "{case}: face {f} has fill {}, but there are {n} fills",
            face.colour.0
        );
        let width = 2.0 * border_map::face_area(&art.borders, face)
            / border_map::face_perimeter(&art.borders, face);
        assert!(
            width >= settings.sliver.0,
            "{case}: face {f} is a sliver ({width} px wide)"
        );
        for lp in std::iter::once(&face.outer).chain(&face.holes) {
            for lobe in lobes(&art.borders, lp) {
                let ring = border_map::loop_ring(&art.borders, &lobe);
                let n = ring.len();
                let length: f64 = (0..n)
                    .map(|i| super::geometry::dist(ring[i], ring[(i + 1) % n]))
                    .sum();
                let width = 2.0 * super::geometry::signed_area(&ring).abs() / length;
                assert!(
                    width >= settings.sliver.0,
                    "{case}: face {f} has a sliver pinched off at a junction ({width} px wide)"
                );
            }
        }
    }
    for fill in 0..n {
        assert!(
            art.borders
                .faces
                .iter()
                .any(|f| usize::from(f.colour.0) == fill),
            "{case}: fill {fill} has no face"
        );
        let label = Label(fill as u16);
        assert!(
            art.borders
                .borders
                .iter()
                .any(|b| b.left == label || b.right == label),
            "{case}: fill {fill} has no border"
        );
    }
}
