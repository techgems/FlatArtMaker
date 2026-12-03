//! The graph's faces as a shared-border map.

use crate::failed;
use crate::graph::{Graph, reversed};
use crate::input::Input;
use kurbo::{PathSeg, Point};
use step_studio_domain::{
    Border, BorderEnds, BorderId, BorderMap, CubicBezier, Face, FilledShapes, Junction, JunctionId,
    Label, Loop, LoopStep, OutputColourId, PxPoint, Result, VectorArt,
};

fn px(p: Point) -> PxPoint {
    PxPoint::new(p.x, p.y)
}

fn cubic(seg: PathSeg) -> CubicBezier {
    match seg {
        PathSeg::Line(l) => CubicBezier::line(px(l.p0), px(l.p1)),
        PathSeg::Quad(q) => {
            let c = q.raise();
            CubicBezier {
                from: px(c.p0),
                ctrl1: px(c.p1),
                ctrl2: px(c.p2),
                to: px(c.p3),
            }
        }
        PathSeg::Cubic(c) => CubicBezier {
            from: px(c.p0),
            ctrl1: px(c.p1),
            ctrl2: px(c.p2),
            to: px(c.p3),
        },
    }
}

fn span(c: &CubicBezier) -> f64 {
    let d = |a: PxPoint, b: PxPoint| (a.x.0 - b.x.0).hypot(a.y.0 - b.y.0);
    d(c.from, c.ctrl1) + d(c.ctrl1, c.ctrl2) + d(c.ctrl2, c.to)
}

/// `p` moved by `to - from`.
fn shifted(p: PxPoint, from: PxPoint, to: PxPoint) -> PxPoint {
    PxPoint::new(p.x.0 + to.x.0 - from.x.0, p.y.0 + to.y.0 - from.y.0)
}

/// Folds curves shorter than `min` into a neighbour, which takes over the
/// gap, so a border never has a curve a mesh would see as a point. Where
/// shapes share an edge, the sweep cuts it into such specks, and one can
/// run backwards: a spike of no width, which no mesh can fill. A moved end
/// takes its control point along, so the curve leaves in the same
/// direction. The border's ends don't move; a border shorter than `min`
/// keeps one curve.
fn without_specks(curves: Vec<CubicBezier>, min: f64) -> Vec<CubicBezier> {
    let Some(end) = curves.last().map(|c| c.to) else {
        return curves;
    };
    let mut out: Vec<CubicBezier> = Vec::with_capacity(curves.len());
    // Where the next kept curve must start: a dropped speck's start.
    let mut carry: Option<PxPoint> = None;
    for mut c in curves {
        if let Some(from) = carry.take() {
            c.ctrl1 = shifted(c.ctrl1, c.from, from);
            c.from = from;
        }
        if span(&c) < min {
            carry = Some(c.from);
        } else {
            out.push(c);
        }
    }
    if let Some(from) = carry {
        // The last curves were specks: the previous curve reaches the end.
        match out.last_mut() {
            Some(last) => {
                last.ctrl2 = shifted(last.ctrl2, last.to, end);
                last.to = end;
            }
            None => out.push(CubicBezier::line(from, end)),
        }
    }
    out
}

/// Where each half-edge sits in the borders: (border, forwards).
struct Placement {
    border: Vec<usize>,
    forwards: Vec<bool>,
    /// Whether a half-edge is the first of its border, walked its way.
    starts: Vec<bool>,
}

/// Runs of half-edges between junctions (vertices not joining exactly two
/// pieces); runs with no junction are closed loops.
fn runs(graph: &Graph) -> Vec<(Vec<usize>, bool)> {
    let mut degree = vec![0; graph.points.len()];
    let mut leaving = vec![Vec::new(); graph.points.len()];
    for h in 0..2 * graph.edges.len() {
        if graph.edges[h / 2].alive {
            degree[graph.tail(h)] += 1;
            leaving[graph.tail(h)].push(h);
        }
    }
    let mut seen = vec![false; graph.edges.len()];
    let mut out = Vec::new();
    // The other way out of a vertex joining two pieces.
    let onward = |h: usize| {
        let v = graph.head(h);
        leaving[v].iter().copied().find(|&o| o != (h ^ 1))
    };
    for v in 0..graph.points.len() {
        if degree[v] == 2 {
            continue;
        }
        for &h in &leaving[v] {
            if seen[h / 2] {
                continue;
            }
            let mut run = vec![h];
            seen[h / 2] = true;
            let mut current = h;
            while degree[graph.head(current)] == 2 {
                let Some(next) = onward(current) else { break };
                seen[next / 2] = true;
                run.push(next);
                current = next;
            }
            out.push((run, false));
        }
    }
    for e in 0..graph.edges.len() {
        if seen[e] || !graph.edges[e].alive {
            continue;
        }
        let mut run = vec![2 * e];
        seen[e] = true;
        let mut current = 2 * e;
        while let Some(next) = onward(current) {
            if seen[next / 2] {
                break;
            }
            seen[next / 2] = true;
            run.push(next);
            current = next;
        }
        out.push((run, true));
    }
    out
}

/// The map, with curves shorter than `min` folded into their neighbours.
pub(crate) fn vector_art(
    shapes: &FilledShapes,
    input: &Input,
    graph: &Graph,
    min: f64,
) -> Result<VectorArt> {
    let faces = graph.faces()?;

    // Fills that show, in the order of the first shape showing each.
    let mut first: Vec<Option<usize>> = vec![None; input.fills.len()];
    for e in graph.edges.iter().filter(|e| e.alive) {
        for side in [e.left, e.right] {
            if let (Some(fill), Some(shape)) = (side.fill, side.shape) {
                let f = &mut first[fill];
                *f = Some(f.map_or(shape, |s| s.min(shape)));
            }
        }
    }
    let mut order: Vec<usize> = (0..input.fills.len())
        .filter(|&f| first[f].is_some())
        .collect();
    order.sort_by_key(|&f| first[f]);
    let mut index = vec![None; input.fills.len()];
    for (i, &f) in order.iter().enumerate() {
        index[f] = Some(i as u16);
    }
    let label = |fill: Option<usize>| fill.and_then(|f| index[f]).map_or(Label::OUTSIDE, Label);

    let mut map = BorderMap {
        width: shapes.width,
        height: shapes.height,
        ..BorderMap::default()
    };
    let mut junction_of = vec![None; graph.points.len()];
    let mut place = Placement {
        border: vec![0; 2 * graph.edges.len()],
        forwards: vec![true; 2 * graph.edges.len()],
        starts: vec![false; 2 * graph.edges.len()],
    };
    let mut junction = |v: usize, map: &mut BorderMap| -> JunctionId {
        *junction_of[v].get_or_insert_with(|| {
            map.junctions.push(Junction {
                at: px(graph.points[v]),
            });
            JunctionId(map.junctions.len() as u32 - 1)
        })
    };
    for (run, closed) in runs(graph) {
        let b = map.borders.len();
        let mut curve = Vec::new();
        for &h in &run {
            let e = &graph.edges[h / 2];
            let path = if h.is_multiple_of(2) {
                e.path.clone()
            } else {
                reversed(&e.path)
            };
            curve.extend(path.segments().map(cubic));
            place.border[h] = b;
            place.border[h ^ 1] = b;
            place.forwards[h] = true;
            place.forwards[h ^ 1] = false;
        }
        place.starts[run[0]] = true;
        place.starts[run[run.len() - 1] ^ 1] = true;
        let ends = if closed {
            BorderEnds::Closed
        } else {
            BorderEnds::Open {
                start: junction(graph.tail(run[0]), &mut map),
                end: junction(graph.head(run[run.len() - 1]), &mut map),
            }
        };
        // A half-edge's face is on its left.
        map.borders.push(Border {
            ends,
            curve: without_specks(curve, min),
            left: label(graph.side(run[0]).fill),
            right: label(graph.side(run[0] ^ 1).fill),
        });
    }

    for face in &faces.faces {
        let Some(fill) = face.fill.and_then(|f| index[f]) else {
            continue;
        };
        let walk = |cycle: usize| -> Result<Loop> {
            let halves = &faces.cycles[cycle].halves;
            let start = halves
                .iter()
                .position(|&h| place.starts[h])
                .ok_or_else(|| failed("a face's outline has no border start"))?;
            let steps = (0..halves.len())
                .map(|i| halves[(start + i) % halves.len()])
                .filter(|&h| place.starts[h])
                .map(|h| LoopStep {
                    border: BorderId(place.border[h] as u32),
                    reversed: !place.forwards[h],
                })
                .collect();
            Ok(Loop { steps })
        };
        map.faces.push(Face {
            colour: OutputColourId(fill),
            outer: walk(face.outer)?,
            holes: face.holes.iter().map(|&h| walk(h)).collect::<Result<_>>()?,
        });
    }
    Ok(VectorArt {
        fills: order.iter().map(|&f| input.fills[f]).collect(),
        borders: map,
    })
}
