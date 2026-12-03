//! The shapes as tagged paths, and which fill shows at a winding number.
//!
//! Contours go into the topology once per distinct set (a tag), however
//! many areas use them: a clip shared by many shapes, or a clip with the
//! same outline as a shape, would otherwise lay many copies of one curve
//! on top of each other.

use crate::windings::Windings;
use kurbo::BezPath;
use step_studio_domain::{Area, Contour, FillRule, FilledShapes, Rgb};

/// An area: its contours' tag, and its fill rule.
#[derive(Debug, Clone, Copy)]
struct AreaRef {
    tag: u32,
    rule: FillRule,
}

/// A shape, by its areas.
struct ShapeRefs {
    fill: usize,
    area: AreaRef,
    /// Each clip's areas. The shape shows inside every clip.
    clips: Vec<Vec<AreaRef>>,
}

pub(crate) struct Input {
    /// Each tag's contours, to find a repeat.
    sets: Vec<Vec<Contour>>,
    shapes: Vec<ShapeRefs>,
    /// For each tag, the shapes whose main area uses it.
    owners: Vec<Vec<usize>>,
    /// The distinct fills, in shape order.
    pub fills: Vec<Rgb>,
    /// Every contour, with its tag.
    pub paths: Vec<(BezPath, u32)>,
}

fn path(contour: &Contour) -> BezPath {
    let mut out = BezPath::new();
    let curves = contour.curves();
    if let Some(first) = curves.first() {
        out.move_to((first.from.x.0, first.from.y.0));
    }
    for c in curves {
        out.curve_to(
            (c.ctrl1.x.0, c.ctrl1.y.0),
            (c.ctrl2.x.0, c.ctrl2.y.0),
            (c.to.x.0, c.to.y.0),
        );
    }
    out.close_path();
    out
}

fn inside(w: &Windings, area: AreaRef) -> bool {
    let n = w.get(area.tag);
    match area.rule {
        FillRule::NonZero => n != 0,
        FillRule::EvenOdd => n % 2 != 0,
    }
}

impl Input {
    pub fn of(art: &FilledShapes) -> Self {
        let mut input = Self {
            sets: Vec::new(),
            shapes: Vec::new(),
            owners: Vec::new(),
            fills: Vec::new(),
            paths: Vec::new(),
        };
        for (k, shape) in art.shapes.iter().enumerate() {
            let fill = match input.fills.iter().position(|&f| f == shape.fill) {
                Some(i) => i,
                None => {
                    input.fills.push(shape.fill);
                    input.fills.len() - 1
                }
            };
            let area = input.add(&shape.area);
            input.owners[area.tag as usize].push(k);
            let clips = shape
                .clips
                .iter()
                .map(|clip| clip.areas.iter().map(|a| input.add(a)).collect())
                .collect();
            input.shapes.push(ShapeRefs { fill, area, clips });
        }
        input
    }

    fn add(&mut self, area: &Area) -> AreaRef {
        let rule = area.rule;
        if let Some(i) = self.sets.iter().position(|s| *s == area.contours) {
            return AreaRef {
                tag: i as u32,
                rule,
            };
        }
        let tag = self.sets.len() as u32;
        self.sets.push(area.contours.clone());
        self.owners.push(Vec::new());
        for contour in &area.contours {
            self.paths.push((path(contour), tag));
        }
        AreaRef { tag, rule }
    }

    /// The topmost shape showing where the windings are `w`, as
    /// `(shape, fill)`: its area contains the point and so does each of
    /// its clips (any area of a clip).
    pub fn shows(&self, w: &Windings) -> Option<(usize, usize)> {
        w.areas()
            .flat_map(|tag| self.owners[tag as usize].iter().copied())
            .filter(|&k| {
                let shape = &self.shapes[k];
                inside(w, shape.area)
                    && shape
                        .clips
                        .iter()
                        .all(|clip| clip.iter().any(|&a| inside(w, a)))
            })
            .max()
            .map(|k| (k, self.shapes[k].fill))
    }
}
