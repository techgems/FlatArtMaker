//! Pipeline step 3: a detected label map for the colour editor, with
//! one detected colour per group of fills that look the same.

use crate::geometry::{P, rings, signed_area};
use crate::groups::{Groups, colour_of, groups};
use step_studio_domain::settings::TraceUpscale;
use step_studio_domain::{
    DetectedColour, DetectedPalette, Detection, Error, Face, Label, LabelMap, Oklab, Result,
    VectorArt,
};

/// Rounds a side up to whole cells, refusing what can't be a label map.
fn cells(side: f64) -> Result<u32> {
    let n = side.ceil();
    if !(1.0..=f64::from(u16::MAX)).contains(&n) {
        return Err(Error::InvalidValue {
            what: "vector art size",
            reason: format!("{side} px can't be rasterised"),
        });
    }
    Ok(n as u32)
}

/// Where the rings cross the horizontal line at `y`, sorted.
fn crossings(rings: &[Vec<P>], y: f64) -> Vec<f64> {
    let mut xs = Vec::new();
    for ring in rings {
        let n = ring.len();
        for i in 0..n {
            let (a, b) = (ring[i], ring[(i + 1) % n]);
            if (a.1 > y) != (b.1 > y) {
                xs.push(a.0 + (y - a.1) * (b.0 - a.0) / (b.1 - a.1));
            }
        }
    }
    xs.sort_by(f64::total_cmp);
    xs
}

/// The face's area: its outer ring's, less its holes'.
fn area(rings: &[Vec<P>]) -> f64 {
    let mut area = rings.iter().map(|r| signed_area(r).abs());
    area.next().unwrap_or(0.0) - area.sum::<f64>()
}

/// Each group's colour: the mean of its fills in OKLab, weighted by area.
/// A group whose faces have no area weighs its fills equally.
fn mean_colours(art: &VectorArt, groups: &Groups, areas: &[f64]) -> Result<Vec<Oklab>> {
    let mut fill_area = vec![0.0; art.fills.len()];
    for (face, &a) in art.borders.faces.iter().zip(areas) {
        if let Some(total) = fill_area.get_mut(usize::from(face.colour.0)) {
            *total += a.max(0.0);
        }
    }
    let mut sums = vec![([0.0; 3], 0.0, [0.0; 3], 0_u32); groups.count];
    for (i, &fill) in art.fills.iter().enumerate() {
        let c = colour_of(fill)?;
        let lab = [c.l(), c.a(), c.b()];
        let (weighted, weight, plain, n) = &mut sums[groups.of_fill[i]];
        for k in 0..3 {
            weighted[k] += lab[k] * fill_area[i];
            plain[k] += lab[k];
        }
        *weight += fill_area[i];
        *n += 1;
    }
    sums.into_iter()
        .map(|(weighted, weight, plain, n)| {
            let [l, a, b] = if weight > 0.0 {
                weighted.map(|v| v / weight)
            } else {
                plain.map(|v| v / f64::from(n.max(1)))
            };
            Oklab::new(l, a, b)
        })
        .collect()
}

pub(crate) fn rasterize(art: &VectorArt) -> Result<Detection> {
    let map = &art.borders;
    let groups = groups(&art.fills)?;
    let group = |face: &Face| {
        groups
            .of_fill
            .get(usize::from(face.colour.0))
            .copied()
            .ok_or_else(|| {
                Error::InvalidInput(format!(
                    "a face has fill {}, which isn't listed",
                    face.colour.0
                ))
            })
    };
    let (w, h) = (cells(map.width.0)?, cells(map.height.0)?);
    let mut labels = vec![Label::OUTSIDE; w as usize * h as usize];
    let mut areas = Vec::with_capacity(map.faces.len());
    for face in &map.faces {
        let label = Label(group(face)? as u16);
        let rings = rings(map, face);
        areas.push(area(&rings));
        let (y0, y1) = rings
            .iter()
            .flatten()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
                (lo.min(p.1), hi.max(p.1))
            });
        // Rows whose centre y + 0.5 lies within the face's height.
        let first = (y0 - 0.5).ceil().max(0.0) as i64;
        let last = ((y1 - 0.5).floor() as i64).min(i64::from(h) - 1);
        for y in first..=last {
            for &[x0, x1] in crossings(&rings, y as f64 + 0.5).as_chunks::<2>().0 {
                // Cells whose centre x + 0.5 lies in [x0, x1).
                let from = (x0 - 0.5).ceil().max(0.0) as i64;
                let to = ((x1 - 0.5).ceil() as i64).min(i64::from(w));
                for x in from..to {
                    labels[y as usize * w as usize + x as usize] = label;
                }
            }
        }
    }
    let mut counts = vec![0_u64; groups.count];
    for label in &labels {
        if let Some(count) = counts.get_mut(usize::from(label.0)) {
            *count += 1;
        }
    }
    let colours = mean_colours(art, &groups, &areas)?
        .into_iter()
        .zip(&counts)
        .map(|(colour, &pixels)| DetectedColour {
            colour,
            pixels: pixels.max(1),
        })
        .collect();
    Ok(Detection {
        palette: DetectedPalette::new(colours)?,
        labels: LabelMap::new(w, h, TraceUpscale::new(1)?, labels)?,
    })
}
