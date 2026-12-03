//! The planar graph of pieces between different fills, its faces, and the
//! sliver merge.
//!
//! Half-edge `2e` runs edge `e` forwards, `2e + 1` backwards. A half-edge's
//! face is the one on its left, so a face's outer walk runs anticlockwise.

use crate::failed;
use crate::input::Input;
use crate::windings::Windings;
use kurbo::{BezPath, ParamCurve, ParamCurveArclen, ParamCurveArea, PathSeg, Point};
use linesweeper::topology::Topology;
use std::collections::{BTreeMap, HashMap};
use step_studio_domain::Result;

/// What shows on one side of a piece: a fill, and the shape it comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Side {
    pub fill: Option<usize>,
    pub shape: Option<usize>,
}

pub(crate) struct Edge {
    pub from: usize,
    pub to: usize,
    pub path: BezPath,
    /// As seen on screen, walking from `from` to `to`.
    pub left: Side,
    pub right: Side,
    /// False once both sides show the same fill: it's no border.
    pub alive: bool,
    length: f64,
    /// kurbo's signed area of `path` (y down).
    area: f64,
}

pub(crate) struct Graph {
    pub points: Vec<Point>,
    pub edges: Vec<Edge>,
    /// Each vertex's leaving half-edges, anticlockwise, dead ones included.
    rotation: Vec<Vec<usize>>,
}

/// A half-edge leaving a vertex, with the windings on either side of it.
struct Ray {
    half: usize,
    angle: f64,
    anticlockwise: Windings,
    clockwise: Windings,
}

/// Above this many rays at a vertex, orders aren't searched exhaustively.
const SEARCH_LIMIT: usize = 8;

/// The anticlockwise order of rays round one vertex.
///
/// The region between a ray and the next one anticlockwise has the same
/// windings on both, so the windings fix the order linesweeper built,
/// which stays right where its slightly moved curves would mislead the
/// angles. Where a region touches itself at the vertex, the windings
/// allow more than one order: then the one closest to the angles wins.
fn rotation(mut rays: Vec<Ray>) -> Vec<usize> {
    rays.sort_by(|a, b| a.angle.total_cmp(&b.angle).then(a.half.cmp(&b.half)));
    let n = rays.len();
    let by_angle: Vec<usize> = rays.iter().map(|r| r.half).collect();
    if n <= 2 {
        return by_angle;
    }
    let fits = |a: usize, b: usize| rays[b].clockwise == rays[a].anticlockwise;
    let order = if n <= SEARCH_LIMIT {
        closest_order(n, &fits)
    } else {
        greedy_order(n, &fits)
    };
    match order {
        Some(order) => order.into_iter().map(|i| rays[i].half).collect(),
        None => by_angle,
    }
}

/// Every cyclic order starting at ray 0 in which each ray fits the next;
/// the one with the fewest pairs out of angle order (rays are indexed by
/// angle).
fn closest_order(n: usize, fits: &dyn Fn(usize, usize) -> bool) -> Option<Vec<usize>> {
    fn search(
        order: &mut Vec<usize>,
        used: &mut [bool],
        fits: &dyn Fn(usize, usize) -> bool,
        best: &mut Option<(usize, Vec<usize>)>,
    ) {
        let n = used.len();
        let last = order[order.len() - 1];
        if order.len() == n {
            if fits(last, order[0]) {
                let swaps = (0..n)
                    .flat_map(|i| (i + 1..n).map(move |j| (i, j)))
                    .filter(|&(i, j)| order[i] > order[j])
                    .count();
                if best.as_ref().is_none_or(|b| swaps < b.0) {
                    *best = Some((swaps, order.clone()));
                }
            }
            return;
        }
        for next in 1..n {
            if !used[next] && fits(last, next) {
                used[next] = true;
                order.push(next);
                search(order, used, fits, best);
                order.pop();
                used[next] = false;
            }
        }
    }
    let mut best = None;
    let mut used = vec![false; n];
    used[0] = true;
    search(&mut vec![0], &mut used, fits, &mut best);
    best.map(|b| b.1)
}

/// From each ray, the first fitting ray anticlockwise by angle; `None`
/// unless that makes one cycle through every ray.
fn greedy_order(n: usize, fits: &dyn Fn(usize, usize) -> bool) -> Option<Vec<usize>> {
    let mut order = Vec::with_capacity(n);
    let mut seen = vec![false; n];
    let mut i = 0;
    while !seen[i] {
        seen[i] = true;
        order.push(i);
        i = (1..n).map(|k| (i + k) % n).find(|&j| fits(i, j))?;
    }
    (order.len() == n && i == 0).then_some(order)
}

/// A closed walk of half-edges with its face on the left.
pub(crate) struct Cycle {
    pub halves: Vec<usize>,
    /// Positive for a face's outer walk (anticlockwise).
    pub area: f64,
    pub length: f64,
}

/// A bounded face: an outer cycle and the cycles of the holes in it.
pub(crate) struct Face {
    pub fill: Option<usize>,
    pub outer: usize,
    pub holes: Vec<usize>,
}

pub(crate) struct Faces {
    pub cycles: Vec<Cycle>,
    pub faces: Vec<Face>,
}

impl Faces {
    /// Twice the area over the perimeter: about the width of a thin face.
    fn width(&self, face: &Face) -> f64 {
        let outer = &self.cycles[face.outer];
        let holes = face.holes.iter().map(|&h| &self.cycles[h]);
        let area = outer.area - holes.clone().map(|c| c.area.abs()).sum::<f64>();
        let length = outer.length + holes.map(|c| c.length).sum::<f64>();
        if length > 0.0 {
            2.0 * area / length
        } else {
            0.0
        }
    }

    pub fn halves<'a>(&'a self, face: &'a Face) -> impl Iterator<Item = usize> + 'a {
        std::iter::once(face.outer)
            .chain(face.holes.iter().copied())
            .flat_map(|c| self.cycles[c].halves.iter().copied())
    }
}

fn seg_length(seg: PathSeg) -> f64 {
    seg.arclen(1e-4)
}

/// `path` run backwards.
pub(crate) fn reversed(path: &BezPath) -> BezPath {
    path.reverse_subpaths()
}

impl Edge {
    fn new(from: usize, to: usize, path: BezPath, left: Side, right: Side) -> Self {
        let length = path.segments().map(seg_length).sum();
        let area = path.segments().map(|s| s.signed_area()).sum();
        Self {
            from,
            to,
            path,
            left,
            right,
            alive: left.fill != right.fill,
            length,
            area,
        }
    }

    /// The angle (y up) this edge leaves `from` at (or `to`, backwards),
    /// towards its point [`REACH`] away.
    fn angle(&self, backwards: bool) -> f64 {
        let segs: Vec<PathSeg> = self.path.segments().collect();
        let seg = if backwards {
            segs[segs.len() - 1].reverse()
        } else {
            segs[0]
        };
        let at = seg.start();
        let towards = at_distance(seg, REACH);
        (at.y - towards.y).atan2(towards.x - at.x)
    }
}

impl Graph {
    pub fn of(input: &Input, eps: f64) -> Result<Self> {
        let paths = input.paths.iter().map(|(p, tag)| (p, *tag));
        let topo: Topology<Windings> = Topology::from_paths(paths, eps)
            .map_err(|e| failed(format!("a contour isn't closed: {e:?}")))?;
        let positions = topo.compute_positions();
        let mut points = Vec::new();
        let mut ids: HashMap<(u64, u64), usize> = HashMap::new();
        let mut vertex = |p: &linesweeper::Point| {
            *ids.entry((p.x.to_bits(), p.y.to_bits()))
                .or_insert_with(|| {
                    points.push(Point::new(p.x, p.y));
                    points.len() - 1
                })
        };
        let side = |w: &Windings| {
            let shown = input.shows(w);
            Side {
                fill: shown.map(|s| s.1),
                shape: shown.map(|s| s.0),
            }
        };
        let mut edges: Vec<Edge> = Vec::new();
        let mut rays: Vec<Vec<Ray>> = Vec::new();
        for s in topo.segment_indices() {
            let (start, end) = (s.first_half(), s.second_half());
            let (from, to) = (vertex(topo.point(start)), vertex(topo.point(end)));
            if from == to {
                continue;
            }
            // Seen from its end point, a half-segment's anticlockwise side
            // is its left: for a segment's start, its left as walked.
            let left = side(topo.winding_counter_clockwise(start));
            let right = side(topo.winding_clockwise(start));
            let edge = Edge::new(from, to, positions[s].path.clone(), left, right);
            let e = edges.len();
            rays.resize_with(rays.len().max(from.max(to) + 1), Vec::new);
            for (half, at, backwards) in [(start, from, false), (end, to, true)] {
                rays[at].push(Ray {
                    half: 2 * e + usize::from(backwards),
                    angle: edge.angle(backwards),
                    anticlockwise: topo.winding_counter_clockwise(half).clone(),
                    clockwise: topo.winding_clockwise(half).clone(),
                });
            }
            edges.push(edge);
        }
        if !edges.iter().any(|e| e.alive) {
            return Err(step_studio_domain::Error::InvalidInput(
                "This SVG shows nothing to print: every shape is hidden, covered or clipped away."
                    .into(),
            ));
        }
        rays.resize_with(points.len(), Vec::new);
        let rotation = rays.into_iter().map(rotation).collect();
        Ok(Self {
            points,
            edges,
            rotation,
        })
    }

    pub fn tail(&self, h: usize) -> usize {
        let e = &self.edges[h / 2];
        if h.is_multiple_of(2) { e.from } else { e.to }
    }

    pub fn head(&self, h: usize) -> usize {
        self.tail(h ^ 1)
    }

    /// The side a half-edge's face is on.
    pub fn side(&self, h: usize) -> Side {
        let e = &self.edges[h / 2];
        if h.is_multiple_of(2) { e.left } else { e.right }
    }

    fn side_mut(&mut self, h: usize) -> &mut Side {
        let e = &mut self.edges[h / 2];
        if h.is_multiple_of(2) {
            &mut e.left
        } else {
            &mut e.right
        }
    }

    pub fn length(&self, h: usize) -> f64 {
        self.edges[h / 2].length
    }

    /// Each vertex's leaving half-edges of live edges, anticlockwise.
    fn rotations(&self) -> Vec<Vec<usize>> {
        self.rotation
            .iter()
            .map(|list| {
                list.iter()
                    .copied()
                    .filter(|&h| self.edges[h / 2].alive)
                    .collect()
            })
            .collect()
    }

    /// A half-edge's points, flattened, without its end.
    fn flat(&self, h: usize, out: &mut Vec<Point>) {
        let e = &self.edges[h / 2];
        let path = if h.is_multiple_of(2) {
            e.path.clone()
        } else {
            reversed(&e.path)
        };
        let mut points = Vec::new();
        kurbo::flatten(path.elements().iter().copied(), 0.01, |el| match el {
            kurbo::PathEl::MoveTo(p) | kurbo::PathEl::LineTo(p) => points.push(p),
            _ => {}
        });
        points.pop();
        out.extend(points);
    }

    /// A point a hair to the left of the middle of a walk's longest
    /// half-edge: inside the walk's face, off every outline.
    fn beside(&self, cycle: &Cycle) -> Point {
        let h = cycle
            .halves
            .iter()
            .copied()
            .max_by(|&a, &b| self.length(a).total_cmp(&self.length(b)))
            .unwrap_or(cycle.halves[0]);
        let e = &self.edges[h / 2];
        let path = if h.is_multiple_of(2) {
            e.path.clone()
        } else {
            reversed(&e.path)
        };
        let segs: Vec<PathSeg> = path.segments().collect();
        let seg = segs[segs.len() / 2];
        let (a, b) = (seg.eval(0.49), seg.eval(0.51));
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let len = dx.hypot(dy).max(f64::MIN_POSITIVE);
        let mid = seg.eval(0.5);
        // Left as seen on screen, with y down.
        let off = 1e-4;
        Point::new(mid.x + dy / len * off, mid.y - dx / len * off)
    }

    pub fn faces(&self) -> Result<Faces> {
        let rotations = self.rotations();
        let mut position = vec![0; 2 * self.edges.len()];
        for list in &rotations {
            for (i, &h) in list.iter().enumerate() {
                position[h] = i;
            }
        }
        // With the face on the left, the next half-edge leaves the head
        // just clockwise of the way back.
        let next = |h: usize| {
            let back = h ^ 1;
            let list = &rotations[self.tail(back)];
            list[(position[back] + list.len() - 1) % list.len()]
        };
        let mut seen = vec![false; 2 * self.edges.len()];
        let mut cycles = Vec::new();
        for start in 0..2 * self.edges.len() {
            if seen[start] || !self.edges[start / 2].alive {
                continue;
            }
            let mut halves = Vec::new();
            let mut h = start;
            while !seen[h] {
                seen[h] = true;
                halves.push(h);
                h = next(h);
            }
            if h != start {
                return Err(failed("a face's outline doesn't close"));
            }
            // kurbo's area is for y down; flip it.
            let area = -halves
                .iter()
                .map(|&h| {
                    let a = self.edges[h / 2].area;
                    if h.is_multiple_of(2) { a } else { -a }
                })
                .sum::<f64>();
            let length = halves.iter().map(|&h| self.length(h)).sum();
            cycles.push(Cycle {
                halves,
                area,
                length,
            });
        }
        // Each connected piece of the graph has one walk round its outside:
        // its most negative. Every other walk is a face's outer walk, even
        // a sliver whose sign a nudged curve flipped.
        let mut piece: Vec<usize> = (0..self.points.len()).collect();
        for e in self.edges.iter().filter(|e| e.alive) {
            let (a, b) = (root(&mut piece, e.from), root(&mut piece, e.to));
            piece[a.max(b)] = a.min(b);
        }
        let mut outside: HashMap<usize, usize> = HashMap::new();
        for (i, c) in cycles.iter().enumerate() {
            let p = root(&mut piece, self.tail(c.halves[0]));
            let entry = outside.entry(p).or_insert(i);
            if c.area < cycles[*entry].area {
                *entry = i;
            }
        }
        let is_outside: Vec<bool> = {
            let mut v = vec![false; cycles.len()];
            for &i in outside.values() {
                v[i] = true;
            }
            v
        };
        let mut faces: Vec<Face> = cycles
            .iter()
            .enumerate()
            .filter(|(i, _)| !is_outside[*i])
            .map(|(i, c)| Face {
                fill: self.side(c.halves[0]).fill,
                outer: i,
                holes: Vec::new(),
            })
            .collect();
        // Each piece's outside walk is a hole in the smallest face of its
        // fill around a point just to its left; none for the outermost.
        let rings: Vec<Vec<Point>> = faces
            .iter()
            .map(|f| {
                let mut ring = Vec::new();
                for &h in &cycles[f.outer].halves {
                    self.flat(h, &mut ring);
                }
                ring
            })
            .collect();
        let mut holes: Vec<usize> = outside.into_values().collect();
        holes.sort_unstable();
        for i in holes {
            let cycle = &cycles[i];
            let p = self.beside(cycle);
            let fill = self.side(cycle.halves[0]).fill;
            let around = faces
                .iter()
                .enumerate()
                .filter(|(f, face)| face.fill == fill && inside(p, &rings[*f]))
                .min_by(|a, b| cycles[a.1.outer].area.total_cmp(&cycles[b.1.outer].area))
                .map(|(f, _)| f);
            if let Some(f) = around {
                faces[f].holes.push(i);
            }
        }
        Ok(Faces { cycles, faces })
    }

    /// A half-edge's share of the area of a walk it's in (y up, so positive
    /// round an anticlockwise walk on screen).
    fn area(&self, h: usize) -> f64 {
        let a = self.edges[h / 2].area;
        if h.is_multiple_of(2) { -a } else { a }
    }

    /// Twice the area over the length of a closed run of half-edges.
    fn width_of(&self, halves: &[usize]) -> f64 {
        let area: f64 = halves.iter().map(|&h| self.area(h)).sum();
        let length: f64 = halves.iter().map(|&h| self.length(h)).sum();
        if length > 0.0 {
            2.0 * area.abs() / length
        } else {
            0.0
        }
    }

    /// The parts of a walk pinched off at a point that are thinner than
    /// `sliver`: each stretch between two visits to one vertex.
    ///
    /// A face can be wide overall and still have such a part: two curves an
    /// export drew almost on top of each other enclose a lens of no area
    /// between two vertices, and the face's walk runs round it as well.
    fn thin_lobes(&self, cycle: &Cycle, sliver: f64) -> Vec<(f64, Vec<usize>)> {
        let n = cycle.halves.len();
        let mut visits: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (i, &h) in cycle.halves.iter().enumerate() {
            visits.entry(self.tail(h)).or_default().push(i);
        }
        let mut thin = Vec::new();
        for at in visits.values().filter(|v| v.len() > 1) {
            for (k, &from) in at.iter().enumerate() {
                let to = at[(k + 1) % at.len()];
                let halves: Vec<usize> = (0..(to + n - from) % n)
                    .map(|i| cycle.halves[(from + i) % n])
                    .collect();
                let width = self.width_of(&halves);
                if width < sliver {
                    thin.push((width, halves));
                }
            }
        }
        thin
    }

    /// Every part thinner than `sliver`, thinnest first: whole faces, then
    /// the thin parts pinched off wider ones.
    fn thin_parts(&self, faces: &Faces, sliver: f64) -> Vec<(f64, Vec<usize>)> {
        let mut thin = Vec::new();
        for face in &faces.faces {
            let width = faces.width(face);
            if width < sliver {
                thin.push((width, faces.halves(face).collect()));
                continue;
            }
            for &c in std::iter::once(&face.outer).chain(&face.holes) {
                thin.extend(self.thin_lobes(&faces.cycles[c], sliver));
            }
        }
        thin.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.cmp(&b.1)));
        thin
    }

    /// Gives every part thinner than `sliver` the fill it shares the most
    /// border with, until none is left. Each round kills at least one edge
    /// (those shared with the chosen fill), so it ends.
    pub fn merge_slivers(&mut self, sliver: f64) -> Result<()> {
        loop {
            let faces = self.faces()?;
            let thin = self.thin_parts(&faces, sliver);
            if thin.is_empty() {
                return Ok(());
            }
            let mut touched = vec![false; self.edges.len()];
            for (_, halves) in thin {
                if halves.iter().any(|&h| touched[h / 2]) {
                    continue;
                }
                // The neighbour with the most shared border, first found on ties.
                let mut shares: Vec<(Side, f64)> = Vec::new();
                for &h in &halves {
                    let other = self.side(h ^ 1);
                    match shares.iter_mut().find(|s| s.0.fill == other.fill) {
                        Some(s) => s.1 += self.length(h),
                        None => shares.push((other, self.length(h))),
                    }
                }
                let Some(&(to, _)) = shares
                    .iter()
                    .reduce(|best, s| if s.1 > best.1 { s } else { best })
                else {
                    continue;
                };
                for &h in &halves {
                    *self.side_mut(h) = to;
                    touched[h / 2] = true;
                }
            }
            for e in &mut self.edges {
                e.alive = e.alive && e.left.fill != e.right.fill;
            }
            if !self.edges.iter().any(|e| e.alive) {
                return Err(step_studio_domain::Error::InvalidInput(
                    "This SVG shows nothing to print: every visible part is thinner than a hair."
                        .into(),
                ));
            }
        }
    }
}

/// How far from a vertex the way a half-edge leaves is measured, in pixels.
const REACH: f64 = 0.02;

/// The first point of `seg` `d` away from its start, or its end when it
/// never gets that far.
fn at_distance(seg: PathSeg, d: f64) -> Point {
    let start = seg.start();
    if seg.end().distance(start) <= d && seg_length(seg) <= d {
        return seg.end();
    }
    // The distance from the start first reaches `d` somewhere in (lo, hi].
    let (mut lo, mut hi) = (0.0, 1.0);
    let mut step = 1.0 / 64.0;
    let mut t: f64 = 0.0;
    while t < 1.0 {
        let next = (t + step).min(1.0);
        if seg.eval(next).distance(start) >= d {
            (lo, hi) = (t, next);
            break;
        }
        t = next;
        step *= 2.0;
    }
    for _ in 0..40 {
        let mid = (lo + hi) / 2.0;
        if seg.eval(mid).distance(start) >= d {
            hi = mid;
        } else {
            lo = mid;
        }
    }
    seg.eval(hi)
}

fn root(parent: &mut [usize], mut i: usize) -> usize {
    while parent[i] != i {
        parent[i] = parent[parent[i]];
        i = parent[i];
    }
    i
}

/// Even-odd point-in-polygon test.
fn inside(p: Point, ring: &[Point]) -> bool {
    let n = ring.len();
    let mut result = false;
    for i in 0..n {
        let (a, b) = (ring[i], ring[(i + n - 1) % n]);
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            result = !result;
        }
    }
    result
}
