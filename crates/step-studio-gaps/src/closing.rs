//! The first half of a closing: which outside cells the solid covers when
//! it grows by a radius.

use crate::grid::Grid;

/// Whether each cell is outside and has its centre within `radius` plus
/// half a cell of a solid cell's centre. A squared Euclidean distance
/// transform, so the cost doesn't grow with the radius.
pub(crate) fn covered(grid: &Grid, radius: f64) -> Vec<bool> {
    let reach = (radius + 0.5).powi(2) + 1e-9;
    let distances = squared_distances(grid);
    (0..grid.len())
        .map(|i| !grid.solid[i] && distances[i] <= reach)
        .collect()
}

/// The squared distance from each cell's centre to the nearest solid
/// cell's centre (Felzenszwalb and Huttenlocher), infinite with no solid.
fn squared_distances(grid: &Grid) -> Vec<f64> {
    let (w, h) = (grid.width, grid.height);
    let mut d: Vec<f64> = grid
        .solid
        .iter()
        .map(|&s| if s { 0.0 } else { f64::INFINITY })
        .collect();
    let mut line = Vec::with_capacity(w.max(h));
    let mut out = vec![0.0; w.max(h)];
    for y in 0..h {
        line.clear();
        line.extend_from_slice(&d[y * w..(y + 1) * w]);
        transform(&line, &mut out[..w]);
        d[y * w..(y + 1) * w].copy_from_slice(&out[..w]);
    }
    for x in 0..w {
        line.clear();
        line.extend((0..h).map(|y| d[y * w + x]));
        transform(&line, &mut out[..h]);
        for (y, &v) in out[..h].iter().enumerate() {
            d[y * w + x] = v;
        }
    }
    d
}

/// One dimension of the transform: `out[q]` is the least `f[p] + (q - p)²`.
fn transform(f: &[f64], out: &mut [f64]) {
    let n = f.len();
    // The parabolas of the lower envelope, and where each starts.
    let mut sites: Vec<usize> = Vec::with_capacity(n);
    let mut starts: Vec<f64> = Vec::with_capacity(n);
    for q in (0..n).filter(|&q| f[q].is_finite()) {
        let crossing =
            |p: usize| ((f[q] + (q * q) as f64) - (f[p] + (p * p) as f64)) / (2.0 * (q - p) as f64);
        while let Some(&p) = sites.last() {
            if crossing(p) <= *starts.last().expect("one start per site") {
                sites.pop();
                starts.pop();
            } else {
                break;
            }
        }
        let start = sites.last().map_or(f64::NEG_INFINITY, |&p| crossing(p));
        sites.push(q);
        starts.push(start);
    }
    if sites.is_empty() {
        out.fill(f64::INFINITY);
        return;
    }
    let mut k = 0;
    for (q, value) in out.iter_mut().enumerate() {
        while k + 1 < sites.len() && starts[k + 1] <= q as f64 {
            k += 1;
        }
        let p = sites[k];
        *value = (q as f64 - p as f64).powi(2) + f[p];
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use step_studio_domain::settings::TraceUpscale;
    use step_studio_domain::{Label, LabelMap};

    /// A row of `pattern` ('#' solid), padded by 4.
    fn row(pattern: &str) -> Grid {
        let labels = pattern
            .chars()
            .map(|c| if c == '#' { Label(0) } else { Label::OUTSIDE })
            .collect();
        let map = LabelMap::new(
            pattern.len() as u32,
            1,
            TraceUpscale::new(1).unwrap(),
            labels,
        )
        .unwrap();
        Grid::new(&map, 4)
    }

    /// Covered cells along the map's row, as a string.
    fn cover(pattern: &str, radius: f64) -> String {
        let grid = row(pattern);
        let covered = covered(&grid, radius);
        (0..pattern.len())
            .map(|x| {
                let i = grid.pad * grid.width + grid.pad + x;
                match (grid.solid[i], covered[i]) {
                    (true, _) => '#',
                    (false, true) => '+',
                    (false, false) => '.',
                }
            })
            .collect()
    }

    #[test]
    fn grows_by_whole_cells_within_the_radius() {
        assert_eq!(cover("#.......", 2.5), "#+++....");
        assert_eq!(cover("#.......", 1.0), "#+......");
    }

    #[test]
    fn openings_up_to_the_width_close() {
        assert_eq!(cover("#.....#", 2.5), "#+++++#", "5 cells");
        assert_eq!(cover("#......#", 2.5), "#++++++#", "6: sampling");
        assert_eq!(cover("#.......#", 2.5), "#+++.+++#", "7 stay open");
    }

    #[test]
    fn distances_match_brute_force() {
        // A scatter of solid cells on a 13 × 11 grid.
        let (w, h) = (13usize, 11usize);
        let solid: Vec<bool> = (0..w * h).map(|i| (i * 7 + i / w) % 23 == 0).collect();
        let labels = solid
            .iter()
            .map(|&s| if s { Label(0) } else { Label::OUTSIDE })
            .collect();
        let map = LabelMap::new(w as u32, h as u32, TraceUpscale::new(1).unwrap(), labels).unwrap();
        let grid = Grid::new(&map, 0);
        let fast = squared_distances(&grid);
        for (i, &fast) in fast.iter().enumerate() {
            let (x, y) = ((i % w) as f64, (i / w) as f64);
            let slow = (0..w * h)
                .filter(|&j| solid[j])
                .map(|j| (x - (j % w) as f64).powi(2) + (y - (j / w) as f64).powi(2))
                .fold(f64::INFINITY, f64::min);
            assert_eq!(fast, slow, "cell {i}");
        }
    }

    #[test]
    fn no_solid_covers_nothing() {
        assert_eq!(cover("....", 3.0), "....");
    }
}
