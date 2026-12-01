//! Step 5 of SVG import: faces take their output colours, paints apply,
//! and neighbouring faces of one colour merge.

use crate::geometry::{P, inside, ring, rings, signed_area, xy};
use crate::groups::groups;
use flatart_domain::{
    Border, BorderEnds, BorderId, BorderMap, ColourMapping, CubicBezier, Error, Face, Junction,
    JunctionId, Label, Loop, LoopStep, OutputColourId, Paint, Result, Stage, VectorArt,
};
use std::collections::BTreeMap;

fn failed(message: String) -> Error {
    Error::StageFailed {
        stage: Stage::Recolour,
        message,
    }
}

/// The faces on each side of every border: (left, right).
fn sides(map: &BorderMap) -> Vec<(Option<usize>, Option<usize>)> {
    let mut sides = vec![(None, None); map.borders.len()];
    for (f, face) in map.faces.iter().enumerate() {
        let fill = Label(face.colour.0);
        for lp in std::iter::once(&face.outer).chain(&face.holes) {
            for step in &lp.steps {
                let i = step.border.0 as usize;
                let Some(border) = map.borders.get(i) else {
                    continue;
                };
                if border.left == fill {
                    sides[i].0 = Some(f);
                } else if border.right == fill {
                    sides[i].1 = Some(f);
                }
            }
        }
    }
    sides
}

/// Each face's output colour: its fill's target, then the paints.
fn colours(
    art: &VectorArt,
    mapping: &ColourMapping,
    paints: &[Paint],
    sides: &[(Option<usize>, Option<usize>)],
) -> Result<Vec<OutputColourId>> {
    let map = &art.borders;
    let groups = groups(&art.fills)?;
    let mut colour = map
        .faces
        .iter()
        .map(|f| {
            groups
                .of_fill
                .get(usize::from(f.colour.0))
                .and_then(|&g| mapping.target(Label(g as u16)))
                .ok_or_else(|| failed(format!("fill {} has no output colour", f.colour.0)))
        })
        .collect::<Result<Vec<_>>>()?;
    if paints.is_empty() {
        return Ok(colour);
    }
    let mut neighbours = vec![Vec::new(); map.faces.len()];
    for &(left, right) in sides {
        if let (Some(a), Some(b)) = (left, right) {
            neighbours[a].push(b);
            neighbours[b].push(a);
        }
    }
    let outlines: Vec<Vec<Vec<P>>> = map.faces.iter().map(|f| rings(map, f)).collect();
    for paint in paints {
        let at = xy(paint.at);
        let Some(start) = outlines.iter().position(|r| inside(at, r)) else {
            continue;
        };
        let old = colour[start];
        if old == paint.colour {
            continue;
        }
        let mut stack = vec![start];
        colour[start] = paint.colour;
        while let Some(f) = stack.pop() {
            for &g in &neighbours[f] {
                if colour[g] == old {
                    colour[g] = paint.colour;
                    stack.push(g);
                }
            }
        }
    }
    Ok(colour)
}

fn find(parent: &mut [usize], mut i: usize) -> usize {
    while parent[i] != i {
        parent[i] = parent[parent[i]];
        i = parent[i];
    }
    i
}

/// A border walked one way: the merged face is always on its right.
#[derive(Debug, Clone, Copy)]
struct Walk {
    border: usize,
    reversed: bool,
}

impl Walk {
    /// As a step of the input map.
    fn original(self) -> LoopStep {
        LoopStep {
            border: BorderId(self.border as u32),
            reversed: self.reversed,
        }
    }

    /// As a step of the output map, whose borders `ids` renumbers.
    fn step(self, ids: &[Option<u32>]) -> LoopStep {
        LoopStep {
            border: BorderId(ids[self.border].unwrap_or_default()),
            reversed: self.reversed,
        }
    }

    /// The junctions it leaves and reaches, or `None` for a closed border.
    fn ends(self, map: &BorderMap) -> Option<(JunctionId, JunctionId)> {
        match map.borders[self.border].ends {
            BorderEnds::Open { start, end } if self.reversed => Some((end, start)),
            BorderEnds::Open { start, end } => Some((start, end)),
            BorderEnds::Closed => None,
        }
    }

    /// The first and last curves, walked this way.
    fn first_last(self, map: &BorderMap) -> (CubicBezier, CubicBezier) {
        let curve = &map.borders[self.border].curve;
        let (first, last) = (curve[0], curve[curve.len() - 1]);
        if self.reversed {
            (last.reversed(), first.reversed())
        } else {
            (first, last)
        }
    }
}

/// The angle of `v` with y pointing up.
fn angle(v: P) -> f64 {
    (-v.1).atan2(v.0)
}

/// From the walk arriving at a junction, the leaving walk that keeps the
/// merged face on the right: the first one anticlockwise from the way
/// back. Directions are taken a little way along each curve, so curves that
/// leave along the same tangent still part.
fn next_walk(map: &BorderMap, arriving: Walk, candidates: &[usize], walks: &[Walk]) -> usize {
    let (_, last) = arriving.first_last(map);
    let at = xy(last.to);
    let towards = |p: P| (p.0 - at.0, p.1 - at.1);
    let back = angle(towards(xy(last.point_at(0.95))));
    let tau = std::f64::consts::TAU;
    let mut best = (f64::INFINITY, candidates[0]);
    for &c in candidates {
        let (first, _) = walks[c].first_last(map);
        let out = angle(towards(xy(first.point_at(0.05))));
        let mut turn = (out - back).rem_euclid(tau);
        if turn == 0.0 {
            turn = tau;
        }
        if turn < best.0 {
            best = (turn, c);
        }
    }
    best.1
}

/// Joins the walks into closed loops.
fn chain(map: &BorderMap, walks: &[Walk]) -> Result<Vec<Vec<Walk>>> {
    let mut leaving: BTreeMap<JunctionId, Vec<usize>> = BTreeMap::new();
    let mut loops = Vec::new();
    for (i, w) in walks.iter().enumerate() {
        match w.ends(map) {
            Some((start, _)) => leaving.entry(start).or_default().push(i),
            None => loops.push(vec![*w]),
        }
    }
    let mut used = vec![false; walks.len()];
    for first in 0..walks.len() {
        let Some((start, _)) = walks[first].ends(map) else {
            continue;
        };
        if used[first] {
            continue;
        }
        used[first] = true;
        let mut lp = vec![walks[first]];
        let mut current = first;
        while let Some((_, end)) = walks[current].ends(map) {
            let mut candidates: Vec<usize> = leaving
                .get(&end)
                .map(|ws| ws.iter().copied().filter(|&c| !used[c]).collect())
                .unwrap_or_default();
            if end == start {
                candidates.push(first);
            }
            if candidates.is_empty() {
                return Err(failed(format!(
                    "a merged face's outline breaks at junction {}",
                    end.0
                )));
            }
            let next = next_walk(map, walks[current], &candidates, walks);
            if next == first {
                break;
            }
            used[next] = true;
            lp.push(walks[next]);
            current = next;
        }
        loops.push(lp);
    }
    Ok(loops)
}

pub(crate) fn recolour(
    art: &VectorArt,
    mapping: &ColourMapping,
    paints: &[Paint],
) -> Result<BorderMap> {
    let map = &art.borders;
    let sides = sides(map);
    let colour = colours(art, mapping, paints, &sides)?;
    let colour_of = |face: Option<usize>| face.map(|f| colour[f]);

    // Borders between faces of one colour go; those faces merge.
    let keep: Vec<bool> = sides
        .iter()
        .map(|&(l, r)| colour_of(l) != colour_of(r))
        .collect();
    let mut parent: Vec<usize> = (0..map.faces.len()).collect();
    for (i, &(l, r)) in sides.iter().enumerate() {
        if let (false, Some(a), Some(b)) = (keep[i], l, r) {
            let (a, b) = (find(&mut parent, a), find(&mut parent, b));
            parent[a.max(b)] = a.min(b);
        }
    }

    // Kept borders and their junctions, renumbered in order.
    let mut border_ids = vec![None; map.borders.len()];
    let mut junction_ids = vec![None; map.junctions.len()];
    let mut out = BorderMap {
        width: map.width,
        height: map.height,
        ..BorderMap::default()
    };
    let mut junction = |id: JunctionId, out: &mut BorderMap| -> Result<JunctionId> {
        let i = id.0 as usize;
        let at = map
            .junction(id)
            .ok_or_else(|| failed(format!("missing junction {i}")))?
            .at;
        Ok(*junction_ids[i].get_or_insert_with(|| {
            out.junctions.push(Junction { at });
            JunctionId(out.junctions.len() as u32 - 1)
        }))
    };
    for (i, border) in map.borders.iter().enumerate() {
        if !keep[i] {
            continue;
        }
        let ends = match border.ends {
            BorderEnds::Open { start, end } => BorderEnds::Open {
                start: junction(start, &mut out)?,
                end: junction(end, &mut out)?,
            },
            BorderEnds::Closed => BorderEnds::Closed,
        };
        let label = |face: Option<usize>| colour_of(face).map_or(Label::OUTSIDE, Label::from);
        border_ids[i] = Some(out.borders.len() as u32);
        out.borders.push(Border {
            ends,
            curve: border.curve.clone(),
            left: label(sides[i].0),
            right: label(sides[i].1),
        });
    }

    // Each merged face: its kept borders, walked with it on the right,
    // chained into loops. The outer loop runs clockwise on screen.
    let mut groups: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for f in 0..map.faces.len() {
        let root = find(&mut parent, f);
        groups.entry(root).or_default().push(f);
    }
    for (root, members) in groups {
        let mut walks = Vec::new();
        for &f in &members {
            let face = &map.faces[f];
            for lp in std::iter::once(&face.outer).chain(&face.holes) {
                for step in &lp.steps {
                    let b = step.border.0 as usize;
                    if keep.get(b).copied().unwrap_or(false) {
                        walks.push(Walk {
                            border: b,
                            reversed: sides[b].0 == Some(f),
                        });
                    }
                }
            }
        }
        let mut loops: Vec<(f64, Loop)> = Vec::new();
        for lp in chain(map, &walks)? {
            let original = Loop {
                steps: lp.iter().map(|w| w.original()).collect(),
            };
            let area = signed_area(&ring(map, &original));
            let steps = lp.iter().map(|w| w.step(&border_ids)).collect();
            loops.push((area, Loop { steps }));
        }
        let outer = loops
            .iter()
            .enumerate()
            .min_by(|a, b| a.1.0.total_cmp(&b.1.0))
            .map(|(i, _)| i)
            .ok_or_else(|| failed(format!("face {root} has no outline left")))?;
        let (_, outer) = loops.remove(outer);
        out.faces.push(Face {
            colour: colour[root],
            outer,
            holes: loops.into_iter().map(|(_, lp)| lp).collect(),
        });
    }
    Ok(out)
}
