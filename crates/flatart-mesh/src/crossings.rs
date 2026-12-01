//! Finding flattened stretches that cross or nearly touch.

use std::collections::HashMap;

type P = (f64, f64);

/// Twice the signed area of a, b, c: positive when they turn anticlockwise.
fn orient(a: P, b: P, c: P) -> f64 {
    (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
}

/// The distance from `p` to the segment a–b.
fn to_segment(p: P, a: P, b: P) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len2 = dx * dx + dy * dy;
    let t = if len2 == 0.0 {
        0.0
    } else {
        (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / len2).clamp(0.0, 1.0)
    };
    (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
}

/// The distance between the segments a–b and c–d: 0 where they cross.
fn distance((a, b): (P, P), (c, d): (P, P)) -> f64 {
    let crosses =
        orient(a, b, c) * orient(a, b, d) < 0.0 && orient(c, d, a) * orient(c, d, b) < 0.0;
    if crosses {
        return 0.0;
    }
    to_segment(a, c, d)
        .min(to_segment(b, c, d))
        .min(to_segment(c, a, b))
        .min(to_segment(d, a, b))
}

/// The segments (pairs of indices into `points`) that cross, or come within
/// `near` of, a segment they share no point with, in index order.
pub fn close(points: &[P], segments: &[(u32, u32)], near: f64) -> Vec<usize> {
    let at = |i: u32| points[i as usize];
    let (mut lo, mut hi) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
    for p in points {
        lo = (lo.0.min(p.0), lo.1.min(p.1));
        hi = (hi.0.max(p.0), hi.1.max(p.1));
    }
    if segments.is_empty() || lo.0 > hi.0 {
        return Vec::new();
    }
    // Bucket the segments, widened by `near`, on a grid about √n cells
    // across, so only segments near each other are compared.
    let across = (segments.len() as f64).sqrt().ceil();
    let cell = ((hi.0 - lo.0).max(hi.1 - lo.1) / across)
        .max(near)
        .max(f64::MIN_POSITIVE);
    let index = |v: f64, origin: f64| ((v - origin) / cell).floor() as i64;
    let mut buckets: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    for (s, &(a, b)) in segments.iter().enumerate() {
        let (p, q) = (at(a), at(b));
        let (x0, x1) = (
            index(p.0.min(q.0) - near, lo.0),
            index(p.0.max(q.0) + near, lo.0),
        );
        let (y0, y1) = (
            index(p.1.min(q.1) - near, lo.1),
            index(p.1.max(q.1) + near, lo.1),
        );
        for x in x0..=x1 {
            for y in y0..=y1 {
                buckets.entry((x, y)).or_default().push(s);
            }
        }
    }
    let mut marked = vec![false; segments.len()];
    for members in buckets.values() {
        for (k, &i) in members.iter().enumerate() {
            for &j in &members[k + 1..] {
                let ((a, b), (c, d)) = (segments[i], segments[j]);
                if a == c || a == d || b == c || b == d {
                    continue;
                }
                if distance((at(a), at(b)), (at(c), at(d))) <= near {
                    marked[i] = true;
                    marked[j] = true;
                }
            }
        }
    }
    (0..segments.len()).filter(|&s| marked[s]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crossing_and_near_segments_are_close_and_others_arent() {
        let points = [
            (0.0, 0.0),
            (10.0, 0.0),
            (5.0, -1.0),
            (5.0, 0.3),
            (0.0, 0.5),
            (10.0, 0.5),
            (0.0, 0.0001),
            (10.0, 0.0001),
        ];
        // 0 crosses 1; 2 is 0.2 away from 1; 3 is 0.0001 away from 0.
        assert_eq!(close(&points, &[(0, 1), (2, 3), (4, 5)], 0.001), [0, 1]);
        assert_eq!(
            close(&points, &[(0, 1), (4, 5)], 0.001),
            Vec::<usize>::new()
        );
        assert_eq!(close(&points, &[(0, 1), (6, 7)], 0.001), [0, 1]);
    }

    #[test]
    fn segments_sharing_a_point_are_never_close() {
        let points = [(0.0, 0.0), (10.0, 0.0), (0.0, 0.0001)];
        assert_eq!(
            close(&points, &[(0, 1), (1, 2)], 0.001),
            Vec::<usize>::new()
        );
    }
}
