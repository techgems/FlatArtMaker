//! Step 3 of SVG import: a detected label map for the colour editor.

use crate::geometry::{P, rings};
use crate::oklab::oklab;
use flatart_domain::settings::TraceUpscale;
use flatart_domain::{
    DetectedColour, DetectedPalette, Detection, Error, Label, LabelMap, Result, VectorArt,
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

pub(crate) fn rasterize(art: &VectorArt) -> Result<Detection> {
    let map = &art.borders;
    let (w, h) = (cells(map.width.0)?, cells(map.height.0)?);
    let mut labels = vec![Label::OUTSIDE; w as usize * h as usize];
    for face in &map.faces {
        let rings = rings(map, face);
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
                    labels[y as usize * w as usize + x as usize] = Label(face.colour.0);
                }
            }
        }
    }
    let mut counts = vec![0_u64; art.fills.len()];
    for label in &labels {
        if let Some(count) = counts.get_mut(usize::from(label.0)) {
            *count += 1;
        }
    }
    let colours = art
        .fills
        .iter()
        .zip(&counts)
        .map(|(&fill, &pixels)| {
            Ok(DetectedColour {
                colour: oklab(fill)?,
                pixels: pixels.max(1),
            })
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(Detection {
        palette: DetectedPalette::new(colours)?,
        labels: LabelMap::new(w, h, TraceUpscale::new(1)?, labels)?,
    })
}
