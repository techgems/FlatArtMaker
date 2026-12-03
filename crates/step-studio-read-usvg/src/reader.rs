//! Walks usvg's tree into filled shapes, refusing what can't be printed.

use crate::convert::{Place, area, rule};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use step_studio_domain::settings::ReadSettings;
use step_studio_domain::{
    Area, Clip, Contour, CubicBezier, Error, FillRule, FilledShape, FilledShapes, Px, PxPoint,
    Result, Rgb,
};
use step_studio_ports::ShapeReader;
use usvg::tiny_skia_path::PathStroker;
use usvg::{ClipPath, Group, ImageHrefResolver, Node, Options, Paint, Transform, Tree};

/// Reads SVGs with usvg.
#[derive(Debug, Clone, Copy, Default)]
pub struct UsvgReader;

/// The user-facing reason a file is refused.
fn refuse(what: &str, hint: &str) -> Error {
    Error::InvalidInput(format!(
        "This SVG uses {what}, which can't be printed. {hint}"
    ))
}

fn not_svg(cause: impl std::fmt::Display) -> Error {
    Error::InvalidInput(format!("This file couldn't be read as an SVG: {cause}"))
}

/// usvg drops text when it has no fonts, so text is looked for in the XML.
fn refuse_text(doc: &usvg::roxmltree::Document) -> Result<()> {
    let svg = "http://www.w3.org/2000/svg";
    let has_text = doc
        .descendants()
        .any(|n| n.tag_name().name() == "text" && n.tag_name().namespace() == Some(svg));
    if has_text {
        return Err(refuse(
            "text",
            "Convert the text to paths (outlines) first.",
        ));
    }
    Ok(())
}

impl ShapeReader for UsvgReader {
    fn read(&self, svg: &[u8], settings: &ReadSettings) -> Result<FilledShapes> {
        let text = std::str::from_utf8(svg).map_err(not_svg)?;
        let xml = usvg::roxmltree::ParsingOptions {
            allow_dtd: true,
            ..Default::default()
        };
        let doc = usvg::roxmltree::Document::parse_with_options(text, xml).map_err(not_svg)?;
        refuse_text(&doc)?;

        // Images are never loaded; finding one refuses the file.
        let image = Arc::new(AtomicBool::new(false));
        let (data, string) = (image.clone(), image.clone());
        let options = Options {
            image_href_resolver: ImageHrefResolver {
                resolve_data: Box::new(move |_, _, _| {
                    data.store(true, Ordering::Relaxed);
                    None
                }),
                resolve_string: Box::new(move |_, _| {
                    string.store(true, Ordering::Relaxed);
                    None
                }),
            },
            ..Options::default()
        };
        let tree = Tree::from_xmltree(&doc, &options).map_err(not_svg)?;
        if image.load(Ordering::Relaxed) {
            return Err(refuse(
                "an embedded image",
                "Only vector shapes can be printed.",
            ));
        }

        let size = tree.size();
        let (w, h) = (f64::from(size.width()), f64::from(size.height()));
        let k = settings.longest_side.0 / w.max(h);
        let mut walker = Walker {
            k,
            shapes: Vec::new(),
        };
        // Nothing outside the SVG's own area shows.
        let canvas = Clip {
            areas: vec![Area {
                contours: vec![rectangle(w * k, h * k)?],
                rule: FillRule::NonZero,
            }],
        };
        walker.group(tree.root(), &mut vec![canvas])?;
        Ok(FilledShapes {
            width: Px(w * k),
            height: Px(h * k),
            shapes: walker.shapes,
        })
    }
}

/// The rectangle from the origin to (`w`, `h`).
fn rectangle(w: f64, h: f64) -> Result<Contour> {
    let p = PxPoint::new;
    let corners = [p(0.0, 0.0), p(w, 0.0), p(w, h), p(0.0, h)];
    Contour::new(
        (0..4)
            .map(|i| CubicBezier::line(corners[i], corners[(i + 1) % 4]))
            .collect(),
    )
}

struct Walker {
    /// Image pixels per SVG user unit.
    k: f64,
    shapes: Vec<FilledShape>,
}

/// A solid colour at full opacity; `None` when invisible.
fn solid(paint: &Paint, opacity: f32) -> Result<Option<Rgb>> {
    if opacity <= 0.0 {
        return Ok(None);
    }
    if opacity < 1.0 {
        return Err(refuse(
            "partial opacity",
            "Make every shape fully opaque or fully hidden.",
        ));
    }
    match paint {
        Paint::Color(c) => Ok(Some(Rgb {
            r: c.red,
            g: c.green,
            b: c.blue,
        })),
        Paint::LinearGradient(_) | Paint::RadialGradient(_) => Err(refuse(
            "a gradient",
            "Use solid colours: each colour is printed in one filament.",
        )),
        Paint::Pattern(_) => Err(refuse(
            "a pattern",
            "Use solid colours: each colour is printed in one filament.",
        )),
    }
}

impl Walker {
    fn place(&self, ts: Transform) -> Place {
        Place { ts, k: self.k }
    }

    fn group(&mut self, g: &Group, clips: &mut Vec<Clip>) -> Result<()> {
        let opacity = g.opacity().get();
        if opacity <= 0.0 {
            return Ok(());
        }
        if opacity < 1.0 {
            return Err(refuse(
                "partial opacity",
                "Make every shape fully opaque or fully hidden.",
            ));
        }
        if g.mask().is_some() {
            return Err(refuse(
                "a mask",
                "Use clip paths, or flatten the masked art.",
            ));
        }
        if !g.filters().is_empty() {
            return Err(refuse(
                "a filter effect",
                "Remove the effect, or flatten it to shapes.",
            ));
        }
        let before = clips.len();
        if let Some(clip) = g.clip_path() {
            self.clip_chain(g.abs_transform(), clip, clips)?;
        }
        for child in g.children() {
            match child {
                Node::Group(c) => self.group(c, clips)?,
                Node::Path(p) => self.path(p, clips)?,
                Node::Image(_) => {
                    return Err(refuse(
                        "an embedded image",
                        "Only vector shapes can be printed.",
                    ));
                }
                Node::Text(_) => {
                    return Err(refuse(
                        "text",
                        "Convert the text to paths (outlines) first.",
                    ));
                }
            }
        }
        clips.truncate(before);
        Ok(())
    }

    /// `clip`, and any clip path on it, each as a `Clip`. `owner` is the
    /// clipped element's transform: clip paths are in its user space.
    fn clip_chain(&self, owner: Transform, clip: &ClipPath, out: &mut Vec<Clip>) -> Result<()> {
        let base = owner.pre_concat(clip.transform());
        let mut areas = Vec::new();
        self.clip_areas(clip.root(), base, &mut areas)?;
        out.push(Clip { areas });
        if let Some(next) = clip.clip_path() {
            self.clip_chain(owner, next, out)?;
        }
        Ok(())
    }

    fn clip_areas(&self, g: &Group, base: Transform, out: &mut Vec<Area>) -> Result<()> {
        for child in g.children() {
            match child {
                Node::Group(c) => {
                    if c.clip_path().is_some() || c.mask().is_some() || !c.filters().is_empty() {
                        return Err(refuse(
                            "a clip path inside a clip path",
                            "Flatten the clip path to plain shapes.",
                        ));
                    }
                    self.clip_areas(c, base, out)?;
                }
                Node::Path(p) if p.is_visible() => {
                    // usvg keeps a clip shape's clip-rule as its fill rule.
                    let r = p.fill().map_or(FillRule::NonZero, |f| rule(f.rule()));
                    let place = self.place(base.pre_concat(p.abs_transform()));
                    out.push(area(p.data(), r, place)?);
                }
                Node::Path(_) => {}
                Node::Image(_) | Node::Text(_) => {
                    return Err(refuse(
                        "text or an image in a clip path",
                        "Convert it to paths first.",
                    ));
                }
            }
        }
        Ok(())
    }

    fn path(&mut self, p: &usvg::Path, clips: &[Clip]) -> Result<()> {
        if !p.is_visible() {
            return Ok(());
        }
        let ts = p.abs_transform();
        let place = self.place(ts);
        let fill = match p.fill() {
            Some(f) => solid(f.paint(), f.opacity().get())?
                .map(|rgb| -> Result<_> { Ok((rgb, area(p.data(), rule(f.rule()), place)?)) })
                .transpose()?,
            None => None,
        };
        let stroke = match p.stroke() {
            Some(s) => match solid(s.paint(), s.opacity().get())? {
                Some(rgb) => self.outline(p, s, ts)?.map(|a| (rgb, a)),
                None => None,
            },
            None => None,
        };
        let parts = match p.paint_order() {
            usvg::PaintOrder::FillAndStroke => [fill, stroke],
            usvg::PaintOrder::StrokeAndFill => [stroke, fill],
        };
        for (fill, area) in parts.into_iter().flatten() {
            if !area.contours.is_empty() {
                self.shapes.push(FilledShape {
                    fill,
                    area,
                    clips: clips.to_vec(),
                });
            }
        }
        Ok(())
    }

    /// The area a stroke covers: the path dashed, then stroked, in its own
    /// space, so a skewing transform skews the stroke too.
    fn outline(&self, p: &usvg::Path, s: &usvg::Stroke, ts: Transform) -> Result<Option<Area>> {
        let mut stroke = s.to_tiny_skia();
        // Precise enough for the image scale, as round joins become curves.
        let resolution = PathStroker::compute_resolution_scale(&ts) * self.k as f32;
        let dashed = match stroke.dash.take() {
            Some(dash) => p.data().dash(&dash, resolution),
            None => Some(p.data().clone()),
        };
        let Some(outline) = dashed.and_then(|d| d.stroke(&stroke, resolution)) else {
            return Ok(None);
        };
        area(&outline, FillRule::NonZero, self.place(ts)).map(Some)
    }
}
