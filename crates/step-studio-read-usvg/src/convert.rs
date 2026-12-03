//! usvg paths to domain contours, in image space.

use step_studio_domain::{Area, Contour, CubicBezier, FillRule, PxPoint, Result};
use usvg::Transform;
use usvg::tiny_skia_path::{Path, PathSegment, Point};

/// Maps a point of a path to image space: through the transform, then
/// scaled by `k` (image pixels per SVG user unit). In `f64`, so only
/// the parser's own 32-bit values round.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Place {
    pub ts: Transform,
    pub k: f64,
}

impl Place {
    fn map(self, p: Point) -> PxPoint {
        let (x, y) = (f64::from(p.x), f64::from(p.y));
        let t = self.ts;
        let (sx, kx, ky, sy) = (
            f64::from(t.sx),
            f64::from(t.kx),
            f64::from(t.ky),
            f64::from(t.sy),
        );
        PxPoint::new(
            (sx * x + kx * y + f64::from(t.tx)) * self.k,
            (ky * x + sy * y + f64::from(t.ty)) * self.k,
        )
    }
}

/// The quadratic `from`, `ctrl`, `to` as a cubic.
fn quad(from: PxPoint, ctrl: PxPoint, to: PxPoint) -> CubicBezier {
    let towards = |a: PxPoint, b: PxPoint| {
        PxPoint::new(
            a.x.0 + (b.x.0 - a.x.0) * 2.0 / 3.0,
            a.y.0 + (b.y.0 - a.y.0) * 2.0 / 3.0,
        )
    };
    CubicBezier {
        from,
        ctrl1: towards(from, ctrl),
        ctrl2: towards(to, ctrl),
        to,
    }
}

/// One subpath being built: its start and its curves so far.
struct Subpath {
    start: PxPoint,
    curves: Vec<CubicBezier>,
}

impl Subpath {
    fn at(&self) -> PxPoint {
        self.curves.last().map_or(self.start, |c| c.to)
    }

    /// Adds `curve` unless it goes nowhere.
    fn push(&mut self, curve: CubicBezier) {
        let still = [curve.ctrl1, curve.ctrl2, curve.to]
            .iter()
            .all(|&p| p == curve.from);
        if !still {
            self.curves.push(curve);
        }
    }

    /// Closes it with a straight line, as SVG fills do, and keeps it if it
    /// has any curve.
    fn finish(mut self, out: &mut Vec<Contour>) -> Result<()> {
        let at = self.at();
        if at != self.start {
            self.push(CubicBezier::line(at, self.start));
        }
        if !self.curves.is_empty() {
            out.push(Contour::new(self.curves)?);
        }
        Ok(())
    }
}

/// The closed contours of `path`, placed in image space.
pub(crate) fn contours(path: &Path, place: Place) -> Result<Vec<Contour>> {
    let mut out = Vec::new();
    let mut current: Option<Subpath> = None;
    for segment in path.segments() {
        match segment {
            PathSegment::MoveTo(p) => {
                if let Some(done) = current.take() {
                    done.finish(&mut out)?;
                }
                current = Some(Subpath {
                    start: place.map(p),
                    curves: Vec::new(),
                });
            }
            PathSegment::LineTo(p) => {
                if let Some(sub) = current.as_mut() {
                    sub.push(CubicBezier::line(sub.at(), place.map(p)));
                }
            }
            PathSegment::QuadTo(c, p) => {
                if let Some(sub) = current.as_mut() {
                    sub.push(quad(sub.at(), place.map(c), place.map(p)));
                }
            }
            PathSegment::CubicTo(c1, c2, p) => {
                if let Some(sub) = current.as_mut() {
                    sub.push(CubicBezier {
                        from: sub.at(),
                        ctrl1: place.map(c1),
                        ctrl2: place.map(c2),
                        to: place.map(p),
                    });
                }
            }
            PathSegment::Close => {
                if let Some(done) = current.take() {
                    let start = done.start;
                    done.finish(&mut out)?;
                    // A segment after `Z` without a move starts where it closed.
                    current = Some(Subpath {
                        start,
                        curves: Vec::new(),
                    });
                }
            }
        }
    }
    if let Some(done) = current {
        done.finish(&mut out)?;
    }
    Ok(out)
}

pub(crate) fn rule(rule: usvg::FillRule) -> FillRule {
    match rule {
        usvg::FillRule::NonZero => FillRule::NonZero,
        usvg::FillRule::EvenOdd => FillRule::EvenOdd,
    }
}

pub(crate) fn area(path: &Path, rule: FillRule, place: Place) -> Result<Area> {
    Ok(Area {
        contours: contours(path, place)?,
        rule,
    })
}
