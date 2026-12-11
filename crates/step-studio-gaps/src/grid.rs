//! The label map as solid and outside cells, padded with outside on every
//! side, so everything beyond the map is one connected exterior.

use std::collections::VecDeque;
use step_studio_domain::LabelMap;

pub(crate) struct Grid {
    pub width: usize,
    pub height: usize,
    /// Outside cells added on each side.
    pub pad: usize,
    pub solid: Vec<bool>,
}

impl Grid {
    pub fn new(labels: &LabelMap, pad: usize) -> Self {
        let (w, h) = (labels.width() as usize, labels.height() as usize);
        let (width, height) = (w + 2 * pad, h + 2 * pad);
        let mut solid = vec![false; width * height];
        for (i, label) in labels.labels().iter().enumerate() {
            let (x, y) = (i % w, i / w);
            solid[(y + pad) * width + x + pad] = !label.is_outside();
        }
        Self {
            width,
            height,
            pad,
            solid,
        }
    }

    pub fn len(&self) -> usize {
        self.width * self.height
    }

    pub fn xy(&self, i: usize) -> (usize, usize) {
        (i % self.width, i / self.width)
    }

    /// Whether cell `i` lies in the map rather than its padding.
    pub fn in_map(&self, i: usize) -> bool {
        let (x, y) = self.xy(i);
        let p = self.pad;
        x >= p && y >= p && x < self.width - p && y < self.height - p
    }

    /// The edge-adjacent neighbours of cell `i`.
    pub fn neighbours(&self, i: usize) -> impl Iterator<Item = usize> + use<> {
        let (x, y) = self.xy(i);
        let (w, h) = (self.width, self.height);
        [
            (x > 0).then(|| i - 1),
            (x + 1 < w).then(|| i + 1),
            (y > 0).then(|| i - w),
            (y + 1 < h).then(|| i + w),
        ]
        .into_iter()
        .flatten()
    }

    /// The cells reachable from `start` through cells that pass `open`.
    pub fn flood(&self, start: usize, open: impl Fn(usize) -> bool) -> Vec<bool> {
        let mut reached = vec![false; self.len()];
        if !open(start) {
            return reached;
        }
        reached[start] = true;
        let mut queue = VecDeque::from([start]);
        while let Some(i) = queue.pop_front() {
            for n in self.neighbours(i) {
                if !reached[n] && open(n) {
                    reached[n] = true;
                    queue.push_back(n);
                }
            }
        }
        reached
    }
}
