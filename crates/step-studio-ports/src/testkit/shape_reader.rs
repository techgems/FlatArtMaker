//! Conformance suite for [`ShapeReader`].

use super::ok;
use crate::ShapeReader;
use step_studio_domain::settings::ReadSettings;
use step_studio_domain::{Area, Error, FillRule, FilledShape, FilledShapes, Px, Rgb};

const RED: Rgb = Rgb { r: 255, g: 0, b: 0 };
const BLUE: Rgb = Rgb { r: 0, g: 0, b: 255 };
const BLACK: Rgb = Rgb { r: 0, g: 0, b: 0 };

/// Coordinates come through 32-bit floats in some parsers.
const CLOSE: f64 = 1e-3;

/// An SVG document with a 100 × 50 view box around `body`.
fn svg(body: &str) -> Vec<u8> {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" width="100%" height="100%" viewBox="0 0 100 50">{body}</svg>"#
    )
    .into_bytes()
}

/// The scale from view-box units to image space with the SVG settings.
fn k() -> f64 {
    ReadSettings::SVG.longest_side.0 / 100.0
}

/// `[x0, y0, x1, y1]` of every curve point of an area, in view-box units.
fn bounds(area: &Area) -> [f64; 4] {
    let mut b = [
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    ];
    for contour in &area.contours {
        for c in contour.curves() {
            for p in [c.from, c.ctrl1, c.ctrl2, c.to] {
                let (x, y) = (p.x.0 / k(), p.y.0 / k());
                b = [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)];
            }
        }
    }
    b
}

fn assert_bounds(shape: &FilledShape, expected: [f64; 4], case: &str) {
    let got = bounds(&shape.area);
    for (g, e) in got.iter().zip(expected) {
        assert!(
            (g - e).abs() < CLOSE,
            "{case}: bounds {got:?}, expected {expected:?}"
        );
    }
}

fn read(reader: &dyn ShapeReader, body: &str, case: &str) -> FilledShapes {
    ok(reader.read(&svg(body), &ReadSettings::SVG), case)
}

fn fills(shapes: &FilledShapes) -> Vec<Rgb> {
    shapes.shapes.iter().map(|s| s.fill).collect()
}

/// Runs every check on `reader`.
pub fn run(reader: &dyn ShapeReader) {
    image_space(reader);
    styles(reader);
    strokes_and_clips(reader);
    hidden_content(reader);
    refused_content(reader);
    deterministic(reader);
}

fn image_space(reader: &dyn ShapeReader) {
    let case = "image space";
    let shapes = read(
        reader,
        r#"<rect x="10" y="10" width="20" height="20" fill="red"/>"#,
        case,
    );
    assert_eq!(
        (shapes.width, shapes.height),
        (Px(1024.0), Px(512.0)),
        "{case}: the longer side must be the settings' longest side"
    );
    assert_eq!(fills(&shapes), [RED], "{case}: one red shape");
    assert_bounds(&shapes.shapes[0], [10.0, 10.0, 30.0, 30.0], case);
    let clips = &shapes.shapes[0].clips;
    assert_eq!(clips.len(), 1, "{case}: clipped to the SVG's area");
    let canvas = FilledShape {
        fill: RED,
        area: clips[0].areas[0].clone(),
        clips: vec![],
    };
    assert_bounds(&canvas, [0.0, 0.0, 100.0, 50.0], case);

    let case = "transforms and use";
    let shapes = read(
        reader,
        r##"<defs><rect id="r" width="10" height="10" fill="blue"/></defs>
           <g transform="translate(50 0)"><rect x="0" y="0" width="10" height="10" fill="red"/></g>
           <use xlink:href="#r" x="20" y="5"/>"##,
        case,
    );
    assert_eq!(fills(&shapes), [RED, BLUE], "{case}: paint order");
    assert_bounds(&shapes.shapes[0], [50.0, 0.0, 60.0, 10.0], case);
    assert_bounds(&shapes.shapes[1], [20.0, 5.0, 30.0, 15.0], case);
}

fn styles(reader: &dyn ShapeReader) {
    let case = "default fill";
    let shapes = read(reader, r#"<path d="M0 0H10V10H0Z"/>"#, case);
    assert_eq!(fills(&shapes), [BLACK], "{case}: no fill means black");
    assert_eq!(shapes.shapes[0].area.rule, FillRule::NonZero, "{case}");

    let case = "inherited fill rule";
    let shapes = read(
        reader,
        r#"<g style="fill-rule:evenodd"><path d="M0 0H10V10H0Z M2 2H8V8H2Z" style="fill:rgb(255,0,0)"/></g>"#,
        case,
    );
    assert_eq!(shapes.shapes[0].area.rule, FillRule::EvenOdd, "{case}");
    assert_eq!(
        shapes.shapes[0].area.contours.len(),
        2,
        "{case}: two contours"
    );
}

fn strokes_and_clips(reader: &dyn ShapeReader) {
    let case = "stroke";
    let shapes = read(
        reader,
        r#"<rect x="10" y="10" width="20" height="20" fill="red" stroke="blue" stroke-width="4"/>"#,
        case,
    );
    assert_eq!(
        fills(&shapes),
        [RED, BLUE],
        "{case}: the fill, then its stroke"
    );
    assert_eq!(shapes.shapes[1].area.rule, FillRule::NonZero, "{case}");
    assert_bounds(&shapes.shapes[1], [8.0, 8.0, 32.0, 32.0], case);

    let case = "clip path";
    let shapes = read(
        reader,
        r##"<clipPath id="c"><rect x="0" y="0" width="15" height="50"/></clipPath>
           <g clip-path="url(#c)"><rect x="10" y="10" width="20" height="20" fill="red"/></g>
           <rect x="40" y="0" width="5" height="5" fill="blue"/>"##,
        case,
    );
    assert_eq!(fills(&shapes), [RED, BLUE], "{case}");
    let clips = &shapes.shapes[0].clips;
    assert_eq!(clips.len(), 2, "{case}: the SVG's area, then the clip path");
    assert_eq!(clips[1].areas.len(), 1, "{case}: of one area");
    let clip = FilledShape {
        fill: RED,
        area: clips[1].areas[0].clone(),
        clips: vec![],
    };
    assert_bounds(&clip, [0.0, 0.0, 15.0, 50.0], case);
    assert_eq!(
        shapes.shapes[1].clips.len(),
        1,
        "{case}: blue has just the SVG's area"
    );
}

fn hidden_content(reader: &dyn ShapeReader) {
    let case = "hidden content";
    let shapes = read(
        reader,
        r#"<rect width="5" height="5" fill="red" display="none"/>
           <rect width="5" height="5" fill="red" visibility="hidden"/>
           <rect width="5" height="5" fill="red" opacity="0"/>
           <g opacity="0"><rect width="5" height="5" fill="red"/></g>
           <rect width="5" height="5" fill="red" fill-opacity="0"/>
           <rect width="5" height="5" fill="none"/>
           <rect x="50" width="5" height="5" fill="blue"/>"#,
        case,
    );
    assert_eq!(fills(&shapes), [BLUE], "{case}: only the visible shape");
}

fn refused_content(reader: &dyn ShapeReader) {
    let cases = [
        ("text", r#"<text x="0" y="10">Hi</text>"#),
        (
            "gradient",
            r##"<linearGradient id="g"><stop offset="0" stop-color="red"/><stop offset="1" stop-color="blue"/></linearGradient><rect width="5" height="5" fill="url(#g)"/>"##,
        ),
        (
            "image",
            r#"<image width="5" height="5" xlink:href="data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8DwHwAFBQIAX8jx0gAAAABJRU5ErkJggg=="/>"#,
        ),
        (
            "mask",
            r##"<mask id="m"><rect width="5" height="5" fill="white"/></mask><rect width="5" height="5" fill="red" mask="url(#m)"/>"##,
        ),
        (
            "filter",
            r##"<filter id="f"><feGaussianBlur stdDeviation="1"/></filter><rect width="5" height="5" fill="red" filter="url(#f)"/>"##,
        ),
        (
            "partial opacity",
            r#"<rect width="5" height="5" fill="red" opacity="0.5"/>"#,
        ),
        (
            "partial fill opacity",
            r#"<rect width="5" height="5" fill="red" fill-opacity="0.5"/>"#,
        ),
    ];
    for (case, body) in cases {
        let result = reader.read(&svg(body), &ReadSettings::SVG);
        assert!(
            matches!(result, Err(Error::InvalidInput(_))),
            "{case}: must be refused with InvalidInput, got {result:?}"
        );
    }
    let result = reader.read(b"not an svg", &ReadSettings::SVG);
    assert!(
        matches!(result, Err(Error::InvalidInput(_))),
        "a file that isn't SVG must be refused with InvalidInput"
    );
}

fn deterministic(reader: &dyn ShapeReader) {
    let body = r#"<g transform="rotate(10)"><circle cx="20" cy="20" r="10" fill="red"/></g>"#;
    let a = read(reader, body, "deterministic");
    let b = read(reader, body, "deterministic");
    assert_eq!(
        a, b,
        "deterministic: the same file must give the same shapes"
    );
}
