//! Conformance suite for [`VectorStages`].

use super::{border_map, ok};
use crate::VectorStages;
use step_studio_domain::{
    Border, BorderEnds, BorderId, BorderMap, ColourMapping, CubicBezier, Face, Junction,
    JunctionId, Label, Loop, LoopStep, OutputColourId, Paint, Px, PxPoint, Rgb, VectorArt,
};

const RED: Rgb = Rgb { r: 255, g: 0, b: 0 };
const BLUE: Rgb = Rgb { r: 0, g: 0, b: 255 };

/// The side of each square, in pixels.
const SIDE: f64 = 10.0;

fn polyline(points: &[(f64, f64)]) -> Vec<CubicBezier> {
    points
        .windows(2)
        .map(|w| CubicBezier::line(PxPoint::new(w[0].0, w[0].1), PxPoint::new(w[1].0, w[1].1)))
        .collect()
}

fn step(border: usize, reversed: bool) -> LoopStep {
    LoopStep {
        border: BorderId(border as u32),
        reversed,
    }
}

/// A row of `SIDE`-pixel squares, square *i* with fill `fills[i]`.
/// Neighbouring squares must have different fills.
pub fn squares(fills: &[u16], palette: Vec<Rgb>) -> VectorArt {
    let n = fills.len();
    let s = SIDE;
    let label = |i: usize| Label(fills[i]);
    let w = s * n as f64;
    let mut map = BorderMap {
        width: Px(w),
        height: Px(s),
        ..BorderMap::default()
    };
    let face = |i: usize, steps: Vec<LoopStep>| Face {
        colour: OutputColourId(fills[i]),
        outer: Loop { steps },
        holes: vec![],
    };
    if n == 1 {
        map.borders.push(Border {
            ends: BorderEnds::Closed,
            curve: polyline(&[(0.0, 0.0), (s, 0.0), (s, s), (0.0, s), (0.0, 0.0)]),
            left: Label::OUTSIDE,
            right: label(0),
        });
        map.faces.push(face(0, vec![step(0, false)]));
        return VectorArt {
            fills: palette,
            borders: map,
        };
    }
    // Junctions: top (10i, 0) is 2(i-1), bottom (10i, 10) is 2(i-1)+1.
    for i in 1..n {
        let x = s * i as f64;
        map.junctions.push(Junction {
            at: PxPoint::new(x, 0.0),
        });
        map.junctions.push(Junction {
            at: PxPoint::new(x, s),
        });
    }
    let top = |i: usize| JunctionId(2 * (i as u32 - 1));
    let bottom = |i: usize| JunctionId(2 * (i as u32 - 1) + 1);
    let x = |i: usize| s * i as f64;
    // Borders 0..n-1: the inner edge at x = 10i, walked down, square i on its left.
    for i in 1..n {
        map.borders.push(Border {
            ends: BorderEnds::Open {
                start: top(i),
                end: bottom(i),
            },
            curve: polyline(&[(x(i), 0.0), (x(i), s)]),
            left: label(i),
            right: label(i - 1),
        });
    }
    let outside = |map: &mut BorderMap, start, end, points: &[(f64, f64)], i| {
        map.borders.push(Border {
            ends: BorderEnds::Open { start, end },
            curve: polyline(points),
            left: Label::OUTSIDE,
            right: label(i),
        });
        map.borders.len() - 1
    };
    let inner = |i: usize| i - 1;
    // The first square's outer edge, from its bottom-right round to its top-right.
    let first = outside(
        &mut map,
        bottom(1),
        top(1),
        &[(s, s), (0.0, s), (0.0, 0.0), (s, 0.0)],
        0,
    );
    map.faces
        .push(face(0, vec![step(first, false), step(inner(1), false)]));
    for i in 1..n - 1 {
        let t = outside(
            &mut map,
            top(i),
            top(i + 1),
            &[(x(i), 0.0), (x(i + 1), 0.0)],
            i,
        );
        let b = outside(
            &mut map,
            bottom(i + 1),
            bottom(i),
            &[(x(i + 1), s), (x(i), s)],
            i,
        );
        map.faces.push(face(
            i,
            vec![
                step(t, false),
                step(inner(i + 1), false),
                step(b, false),
                step(inner(i), true),
            ],
        ));
    }
    let l = n - 1;
    let last = outside(
        &mut map,
        top(l),
        bottom(l),
        &[(x(l), 0.0), (w, 0.0), (w, s), (x(l), s)],
        l,
    );
    map.faces
        .push(face(l, vec![step(inner(l), true), step(last, false)]));
    VectorArt {
        fills: palette,
        borders: map,
    }
}

fn identity(n: u16) -> ColourMapping {
    ColourMapping {
        targets: (0..n).map(OutputColourId).collect(),
    }
}

fn paint(x: f64, y: f64, colour: u16) -> Paint {
    Paint {
        at: PxPoint::new(x, y),
        colour: OutputColourId(colour),
    }
}

/// Each output colour's face count and total area, by colour.
fn coverage(map: &BorderMap) -> Vec<(u16, usize, f64)> {
    let mut out: Vec<(u16, usize, f64)> = Vec::new();
    for face in &map.faces {
        let area = border_map::face_area(map, face);
        match out.iter_mut().find(|e| e.0 == face.colour.0) {
            Some(e) => {
                e.1 += 1;
                e.2 += area;
            }
            None => out.push((face.colour.0, 1, area)),
        }
    }
    out.sort_by_key(|e| e.0);
    out
}

fn assert_coverage(map: &BorderMap, expected: &[(u16, usize, f64)], case: &str) {
    border_map::check(map, case);
    let got = coverage(map);
    assert_eq!(
        got.len(),
        expected.len(),
        "{case}: colours {got:?}, expected {expected:?}"
    );
    for (g, e) in got.iter().zip(expected) {
        assert!(
            g.0 == e.0 && g.1 == e.1 && (g.2 - e.2).abs() < 1e-6,
            "{case}: colours {got:?}, expected {expected:?}"
        );
    }
}

/// Runs every check on `stages`.
pub fn run(stages: &dyn VectorStages) {
    rasterize(stages);
    recolour(stages);
}

fn rasterize(stages: &dyn VectorStages) {
    let case = "rasterize";
    let art = squares(&[0, 1, 0], vec![RED, BLUE]);
    let detection = ok(stages.rasterize(&art), case);
    let labels = &detection.labels;
    assert_eq!(
        (labels.width(), labels.height()),
        (30, 10),
        "{case}: one cell per pixel"
    );
    assert_eq!(labels.upscale().get(), 1, "{case}: upscale 1");
    for (x, expected) in [(5, 0), (15, 1), (25, 0)] {
        assert_eq!(
            labels.get(x, 5),
            Some(Label(expected)),
            "{case}: cell ({x}, 5)"
        );
    }
    let colours = detection.palette.colours();
    assert_eq!(colours.len(), 2, "{case}: one detected colour per fill");
    assert_eq!(
        colours.iter().map(|c| c.pixels).collect::<Vec<_>>(),
        [200, 100],
        "{case}: cell counts"
    );
    // OKLab lightness of pure sRGB red and blue.
    for (c, l) in colours.iter().zip([0.627_955, 0.452_014]) {
        assert!(
            (c.colour.l() - l).abs() < 1e-3,
            "{case}: L {} for {l}",
            c.colour.l()
        );
    }
    let again = ok(stages.rasterize(&art), case);
    assert_eq!(detection, again, "{case}: not deterministic");
}

fn recolour(stages: &dyn VectorStages) {
    let art = squares(&[0, 1, 0], vec![RED, BLUE]);
    let run = |mapping: &ColourMapping, paints: &[Paint], case: &str| {
        let map = ok(stages.recolour(&art, mapping, paints), case);
        let again = ok(stages.recolour(&art, mapping, paints), case);
        assert_eq!(map, again, "{case}: not deterministic");
        map
    };

    let case = "recolour by the mapping";
    let map = run(&identity(2), &[], case);
    assert_coverage(&map, &[(0, 2, 200.0), (1, 1, 100.0)], case);

    let case = "one colour merges every face";
    let one = ColourMapping {
        targets: vec![OutputColourId(16), OutputColourId(16)],
    };
    let map = run(&one, &[], case);
    assert_coverage(&map, &[(16, 1, 300.0)], case);

    let case = "a paint recolours the face under it";
    let map = run(&identity(2), &[paint(5.0, 5.0, 1)], case);
    assert_coverage(&map, &[(0, 1, 100.0), (1, 1, 200.0)], case);

    let case = "a paint floods neighbours of the same colour";
    let map = run(
        &identity(2),
        &[paint(5.0, 5.0, 1), paint(15.0, 5.0, 2)],
        case,
    );
    assert_coverage(&map, &[(0, 1, 100.0), (2, 1, 200.0)], case);

    let case = "a paint on no face does nothing";
    let map = run(&identity(2), &[paint(50.0, 5.0, 1)], case);
    assert_coverage(&map, &[(0, 2, 200.0), (1, 1, 100.0)], case);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_squares_fixture_is_a_valid_border_map() {
        for fills in [&[0][..], &[0, 1], &[0, 1, 0], &[0, 1, 2, 1]] {
            let art = squares(fills, vec![RED, BLUE, RED]);
            border_map::check(&art.borders, "squares");
            let total: f64 = art
                .borders
                .faces
                .iter()
                .map(|f| border_map::face_area(&art.borders, f))
                .sum();
            assert!((total - 100.0 * fills.len() as f64).abs() < 1e-9);
        }
    }
}
