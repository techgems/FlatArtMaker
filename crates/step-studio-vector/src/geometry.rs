//! Polylines from a border map's curves, for sampling and point tests.

use step_studio_domain::{BorderMap, CubicBezier, Face, Loop, PxPoint};

pub(crate) type P = (f64, f64);

pub(crate) fn xy(p: PxPoint) -> P {
    (p.x.0, p.y.0)
}

fn dist(a: P, b: P) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// Distance from `p` to the line through `a` and `b` (or to `a` when they meet).
fn off_line(p: P, a: P, b: P) -> f64 {
    let len = dist(a, b);
    if len == 0.0 {
        return dist(p, a);
    }
    ((b.0 - a.0) * (a.1 - p.1) - (a.0 - p.0) * (b.1 - a.1)).abs() / len
}

/// Points along `curve` after its start: one per 2 px of control net, or
/// just the end for a straight curve. Close enough for sampling pixels.
fn flatten_into(curve: &CubicBezier, out: &mut Vec<P>) {
    let (a, b, c, d) = (
        xy(curve.from),
        xy(curve.ctrl1),
        xy(curve.ctrl2),
        xy(curve.to),
    );
    let straight = off_line(b, a, d) < 1e-3 && off_line(c, a, d) < 1e-3;
    let net = dist(a, b) + dist(b, c) + dist(c, d);
    let n = if straight {
        1
    } else {
        ((net / 2.0).ceil() as usize).clamp(2, 256)
    };
    for k in 1..=n {
        out.push(xy(curve.point_at(k as f64 / n as f64)));
    }
}

/// A run of curves as a polyline, from the first curve's start.
pub(crate) fn polyline(curves: &[CubicBezier]) -> Vec<P> {
    let mut points: Vec<P> = curves.first().map(|c| xy(c.from)).into_iter().collect();
    for curve in curves {
        flatten_into(curve, &mut points);
    }
    points
}

/// A loop's outline as a closed polyline (the first point isn't repeated).
pub(crate) fn ring(map: &BorderMap, lp: &Loop) -> Vec<P> {
    let mut out = Vec::new();
    for step in &lp.steps {
        let Some(border) = map.border(step.border) else {
            continue;
        };
        let mut points = polyline(&border.curve);
        if step.reversed {
            points.reverse();
        }
        points.pop();
        out.extend(points);
    }
    out
}

/// The face's outer loop and holes as polylines.
pub(crate) fn rings(map: &BorderMap, face: &Face) -> Vec<Vec<P>> {
    std::iter::once(&face.outer)
        .chain(&face.holes)
        .map(|lp| ring(map, lp))
        .collect()
}

/// Even-odd test over every ring, so a point in a hole is outside.
pub(crate) fn inside(p: P, rings: &[Vec<P>]) -> bool {
    let mut result = false;
    for ring in rings {
        let n = ring.len();
        for i in 0..n {
            let (a, b) = (ring[i], ring[(i + n - 1) % n]);
            if (a.1 > p.1) != (b.1 > p.1) && p.0 < (b.0 - a.0) * (p.1 - a.1) / (b.1 - a.1) + a.0 {
                result = !result;
            }
        }
    }
    result
}

/// Signed area with y flipped to point up: positive when the ring runs
/// anticlockwise as seen on screen.
pub(crate) fn signed_area(ring: &[P]) -> f64 {
    let n = ring.len();
    -(0..n)
        .map(|i| {
            let (a, b) = (ring[i], ring[(i + 1) % n]);
            a.0 * b.1 - b.0 * a.1
        })
        .sum::<f64>()
        / 2.0
}
