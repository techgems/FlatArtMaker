//! Conformance suite for [`BorderTracer`].

use super::{border_map, fixtures, ok};
use crate::{BorderTracer, CurveFitter};
use step_studio_domain::{BorderMap, LabelMap};

/// Runs every check on `tracer`, fitting curves with `fitter`.
pub fn run(tracer: &dyn BorderTracer, fitter: &dyn CurveFitter) {
    let settings = fixtures::trace_settings();
    for (case, labels) in fixtures::all_label_maps() {
        let map = ok(tracer.trace(&labels, &settings, fitter), case);
        check(&labels, &map, case);
        let again = ok(tracer.trace(&labels, &settings, fitter), case);
        assert_eq!(map, again, "{case}: not deterministic");
    }
}

/// Checks one border map against the label map it was traced from.
pub fn check(labels: &LabelMap, map: &BorderMap, case: &str) {
    let k = f64::from(labels.upscale().get());
    assert_eq!(
        (map.width.0, map.height.0),
        (
            f64::from(labels.width()) / k,
            f64::from(labels.height()) / k
        ),
        "{case}: size must be the label map's size in source pixels"
    );
    border_map::check(map, case);

    let expected = count_areas(labels);
    assert_eq!(
        map.faces.len(),
        expected,
        "{case}: {} faces for {expected} 4-connected areas",
        map.faces.len()
    );
}

/// Counts 4-connected areas of non-outside labels.
fn count_areas(labels: &LabelMap) -> usize {
    let (w, h) = (labels.width(), labels.height());
    let mut seen = vec![false; (w * h) as usize];
    let mut areas = 0;
    for start in 0..(w * h) {
        let label = labels.labels()[start as usize];
        if seen[start as usize] || label.is_outside() {
            continue;
        }
        areas += 1;
        let mut stack = vec![start];
        seen[start as usize] = true;
        while let Some(cell) = stack.pop() {
            let (x, y) = (cell % w, cell / w);
            let neighbours = [
                (x > 0).then(|| cell - 1),
                (x + 1 < w).then(|| cell + 1),
                (y > 0).then(|| cell - w),
                (y + 1 < h).then(|| cell + w),
            ];
            for n in neighbours.into_iter().flatten() {
                if !seen[n as usize] && labels.labels()[n as usize] == label {
                    seen[n as usize] = true;
                    stack.push(n);
                }
            }
        }
    }
    areas
}
