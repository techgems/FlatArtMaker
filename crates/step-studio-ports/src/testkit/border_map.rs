//! Structural checks shared by every stage that builds a shared-border map:
//! the `BorderTracer`'s rules for borders, loops and sharing.

use super::geometry::{sample, segments_cross};
use std::collections::HashMap;
use step_studio_domain::{BorderEnds, BorderMap, Label, Loop, PxPoint};

/// Checks borders, loops, sharing and crossings. Panics naming the broken rule.
pub fn check(map: &BorderMap, case: &str) {
    check_borders(map, case);
    check_faces(map, case);
    check_sharing(map, case);
    check_crossings(map, case);
}

fn check_borders(map: &BorderMap, case: &str) {
    for (i, border) in map.borders.iter().enumerate() {
        let (Some(start), Some(end)) = (border.start(), border.end()) else {
            panic!("{case}: border {i} has no curve");
        };
        assert_ne!(
            border.left, border.right,
            "{case}: border {i} has the same label on both sides"
        );
        for (j, pair) in border.curve.windows(2).enumerate() {
            assert_eq!(
                pair[0].to,
                pair[1].from,
                "{case}: border {i} breaks between curves {j} and {}",
                j + 1
            );
        }
        match border.ends {
            BorderEnds::Closed => {
                assert_eq!(start, end, "{case}: closed border {i} doesn't close");
            }
            BorderEnds::Open { start: s, end: e } => {
                let junction = |id: step_studio_domain::JunctionId| {
                    map.junction(id)
                        .unwrap_or_else(|| {
                            panic!("{case}: border {i} names missing junction {}", id.0)
                        })
                        .at
                };
                assert_eq!(
                    start,
                    junction(s),
                    "{case}: border {i} doesn't start at its junction"
                );
                assert_eq!(
                    end,
                    junction(e),
                    "{case}: border {i} doesn't end at its junction"
                );
            }
        }
    }
}

/// The start and end of a loop step, in walking order.
fn step_ends(
    map: &BorderMap,
    step: &step_studio_domain::LoopStep,
    case: &str,
) -> (PxPoint, PxPoint) {
    let border = map
        .border(step.border)
        .unwrap_or_else(|| panic!("{case}: a loop names missing border {}", step.border.0));
    let (start, end) = (border.start(), border.end());
    let (Some(start), Some(end)) = (start, end) else {
        panic!("{case}: border {} has no curve", step.border.0);
    };
    if step.reversed {
        (end, start)
    } else {
        (start, end)
    }
}

fn check_loop(map: &BorderMap, lp: &Loop, case: &str, what: &str) {
    assert!(!lp.steps.is_empty(), "{case}: {what} is empty");
    let n = lp.steps.len();
    for i in 0..n {
        let (_, end) = step_ends(map, &lp.steps[i], case);
        let (next_start, _) = step_ends(map, &lp.steps[(i + 1) % n], case);
        assert_eq!(end, next_start, "{case}: {what} breaks after step {i}");
    }
}

fn check_faces(map: &BorderMap, case: &str) {
    for (f, face) in map.faces.iter().enumerate() {
        assert!(
            !Label::from(face.colour).is_outside(),
            "{case}: face {f} is outside"
        );
        check_loop(map, &face.outer, case, &format!("face {f} outer loop"));
        for (h, hole) in face.holes.iter().enumerate() {
            check_loop(map, hole, case, &format!("face {f} hole {h}"));
        }
    }
}

fn check_sharing(map: &BorderMap, case: &str) {
    // (border, label) → number of loops of faces with that label using the border.
    let mut uses: HashMap<(u32, Label), usize> = HashMap::new();
    for face in &map.faces {
        let label = Label::from(face.colour);
        for lp in std::iter::once(&face.outer).chain(&face.holes) {
            for step in &lp.steps {
                *uses.entry((step.border.0, label)).or_default() += 1;
            }
        }
    }
    for (i, border) in map.borders.iter().enumerate() {
        for side in [border.left, border.right] {
            if !side.is_outside() {
                let n = uses.remove(&(i as u32, side)).unwrap_or(0);
                assert_eq!(
                    n, 1,
                    "{case}: border {i} is used {n} times by label {} (expected once)",
                    side.0
                );
            }
        }
    }
    if let Some(((border, label), _)) = uses.into_iter().next() {
        panic!(
            "{case}: a face of label {} uses border {border}, which doesn't touch it",
            label.0
        );
    }
}

fn check_crossings(map: &BorderMap, case: &str) {
    let lines: Vec<_> = map.borders.iter().map(|b| sample(&b.curve, 16)).collect();
    for (i, a) in lines.iter().enumerate() {
        for (j, b) in lines.iter().enumerate().skip(i + 1) {
            for sa in a.windows(2) {
                for sb in b.windows(2) {
                    assert!(
                        !segments_cross(sa[0], sa[1], sb[0], sb[1]),
                        "{case}: borders {i} and {j} cross near {:?}",
                        sa[0]
                    );
                }
            }
        }
    }
}

/// A loop's outline as a polyline, 16 points per curve.
pub fn loop_ring(map: &BorderMap, lp: &Loop) -> Vec<(f64, f64)> {
    let mut ring = Vec::new();
    for step in &lp.steps {
        let Some(border) = map.border(step.border) else {
            continue;
        };
        let mut points = sample(&border.curve, 16);
        if step.reversed {
            points.reverse();
        }
        points.pop();
        ring.extend(points);
    }
    ring
}

/// A face's area: its outer loop's, less its holes'.
pub fn face_area(map: &BorderMap, face: &step_studio_domain::Face) -> f64 {
    let area = |lp| super::geometry::signed_area(&loop_ring(map, lp)).abs();
    area(&face.outer) - face.holes.iter().map(area).sum::<f64>()
}

/// A face's perimeter: its outer loop's plus its holes'.
pub fn face_perimeter(map: &BorderMap, face: &step_studio_domain::Face) -> f64 {
    let length = |lp| {
        let ring = loop_ring(map, lp);
        let n = ring.len();
        (0..n)
            .map(|i| super::geometry::dist(ring[i], ring[(i + 1) % n]))
            .sum::<f64>()
    };
    length(&face.outer) + face.holes.iter().map(length).sum::<f64>()
}

/// Whether `p` lies inside a face: inside its outer loop and in none of its holes.
pub fn face_contains(map: &BorderMap, face: &step_studio_domain::Face, p: (f64, f64)) -> bool {
    use super::geometry::inside;
    inside(p, &loop_ring(map, &face.outer))
        && !face.holes.iter().any(|h| inside(p, &loop_ring(map, h)))
}
