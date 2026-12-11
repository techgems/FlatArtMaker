//! The areas a closing cuts off from the exterior, deep enough to be behind
//! a gap, and where each one's opening is.

use crate::closing::covered;
use crate::grid::Grid;
use std::collections::VecDeque;
use step_studio_domain::{Gap, GapSettings, LabelMap, PxPoint};

pub(crate) fn gaps(labels: &LabelMap, settings: &GapSettings) -> Vec<Gap> {
    let scale = f64::from(labels.upscale().get());
    let width = settings.width.0 * scale;
    let radius = width / 2.0;
    // Wider than the radius, so the corner is never covered and the
    // exterior stays one area around the map.
    let grid = Grid::new(labels, radius.ceil() as usize + 2);
    let covered = covered(&grid, radius);
    let drawn = grid.flood(0, |i| !grid.solid[i]);
    let closed = grid.flood(0, |i| !grid.solid[i] && !covered[i]);
    let depth = depth(&grid, &drawn, &closed);
    let behind = |i: usize| drawn[i] && !closed[i] && depth[i] as f64 > width;

    let mut seen = vec![false; grid.len()];
    let mut gaps: Vec<Gap> = Vec::new();
    for start in 0..grid.len() {
        if seen[start] || !behind(start) {
            continue;
        }
        let area = grid.flood(start, behind);
        let cells: Vec<usize> = (0..grid.len()).filter(|&i| area[i]).collect();
        for &i in &cells {
            seen[i] = true;
        }
        let mouth = mouth(&grid, &cells, &drawn, &closed);
        let (x, y) = mean(&grid, &mouth);
        let at = PxPoint::new(x / scale, y / scale);
        let behind = cells.len() as f64 / (scale * scale);
        // Areas reached through one opening are one gap.
        match gaps.iter_mut().find(|gap| gap.at == at) {
            Some(gap) => gap.behind += behind,
            None => gaps.push(Gap { at, behind }),
        }
    }
    gaps.retain(|gap| gap.behind >= settings.min_behind.0);
    gaps.sort_by(|a, b| {
        a.at.y
            .0
            .total_cmp(&b.at.y.0)
            .then(a.at.x.0.total_cmp(&b.at.x.0))
    });
    gaps
}

/// Each drawn exterior cell's distance in edge steps, through drawn
/// exterior, from the exterior left after closing; `usize::MAX` elsewhere.
fn depth(grid: &Grid, drawn: &[bool], closed: &[bool]) -> Vec<usize> {
    let mut depth = vec![usize::MAX; grid.len()];
    let mut queue: VecDeque<usize> = (0..grid.len()).filter(|&i| closed[i]).collect();
    for &i in &queue {
        depth[i] = 0;
    }
    while let Some(i) = queue.pop_front() {
        for n in grid.neighbours(i) {
            if drawn[n] && depth[n] == usize::MAX {
                depth[n] = depth[i] + 1;
                queue.push_back(n);
            }
        }
    }
    depth
}

/// The cells nearest `area`, in edge steps through drawn exterior cells
/// in the map, that touch the exterior left after closing or the map's
/// edge: the outer end of its opening.
fn mouth(grid: &Grid, area: &[usize], drawn: &[bool], closed: &[bool]) -> Vec<usize> {
    let passable = |i: usize| drawn[i] && !closed[i] && grid.in_map(i);
    let at_exterior = |i: usize| grid.neighbours(i).any(|n| closed[n] || !grid.in_map(n));
    let mut reached = vec![false; grid.len()];
    let mut layer: Vec<usize> = area.to_vec();
    for &i in &layer {
        reached[i] = true;
    }
    while !layer.is_empty() {
        let found: Vec<usize> = layer.iter().copied().filter(|&i| at_exterior(i)).collect();
        if !found.is_empty() {
            return found;
        }
        let mut next = Vec::new();
        for &i in &layer {
            for n in grid.neighbours(i) {
                if !reached[n] && passable(n) {
                    reached[n] = true;
                    next.push(n);
                }
            }
        }
        next.sort_unstable();
        layer = next;
    }
    // Unreachable: the area is drawn exterior, so a path leads out.
    area.to_vec()
}

/// The mean cell centre of `cells`, in map cells.
fn mean(grid: &Grid, cells: &[usize]) -> (f64, f64) {
    let n = cells.len() as f64;
    let (sx, sy) = cells.iter().fold((0.0, 0.0), |(sx, sy), &i| {
        let (x, y) = grid.xy(i);
        (
            sx + (x - grid.pad) as f64 + 0.5,
            sy + (y - grid.pad) as f64 + 0.5,
        )
    });
    (sx / n, sy / n)
}
