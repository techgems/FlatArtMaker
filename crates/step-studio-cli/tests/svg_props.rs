//! Property tests for SVG input: random overlapping shapes through the
//! whole wired pipeline.

use proptest::prelude::*;
use step_studio_cli::Job;
use step_studio_domain::ExportOptions;
use step_studio_domain::settings::FlattenSettings;
use step_studio_ports::testkit::mesh::assert_model_watertight;
use step_studio_ports::testkit::shape_flattener;

const FILLS: [&str; 4] = ["#141414", "#f5f0e1", "#f0c81e", "#285ac8"];

/// One shape in a 100 × 100 view box: a rectangle, a circle, or a
/// rectangle with an even-odd hole, possibly rotated.
#[derive(Debug, Clone)]
enum Shape {
    Rect { x: f64, y: f64, w: f64, h: f64 },
    Circle { cx: f64, cy: f64, r: f64 },
    Ring { x: f64, y: f64, size: f64 },
}

fn shape() -> impl Strategy<Value = (Shape, usize, f64)> {
    let rect = (0.0..80.0f64, 0.0..80.0f64, 5.0..60.0f64, 5.0..60.0f64)
        .prop_map(|(x, y, w, h)| Shape::Rect { x, y, w, h });
    let circle = (10.0..90.0f64, 10.0..90.0f64, 3.0..40.0f64)
        .prop_map(|(cx, cy, r)| Shape::Circle { cx, cy, r });
    let ring = (0.0..70.0f64, 0.0..70.0f64, 12.0..40.0f64).prop_map(|(x, y, size)| Shape::Ring {
        x,
        y,
        size,
    });
    (
        prop_oneof![rect, circle, ring],
        0..FILLS.len(),
        0.0..90.0f64,
    )
}

fn svg(shapes: &[(Shape, usize, f64)]) -> Vec<u8> {
    let mut body = String::new();
    for (shape, fill, angle) in shapes {
        let fill = FILLS[*fill];
        let element = match shape {
            Shape::Rect { x, y, w, h } => {
                format!(r#"<rect x="{x}" y="{y}" width="{w}" height="{h}""#)
            }
            Shape::Circle { cx, cy, r } => format!(r#"<circle cx="{cx}" cy="{cy}" r="{r}""#),
            Shape::Ring { x, y, size } => {
                let (i, s) = (size / 4.0, size / 2.0);
                format!(
                    r#"<path fill-rule="evenodd" d="M{x} {y}h{size}v{size}h-{size}Z M{} {}h{s}v{s}h-{s}Z""#,
                    x + i,
                    y + i
                )
            }
        };
        body.push_str(&format!(
            r#"{element} fill="{fill}" transform="rotate({angle} 50 50)"/>"#
        ));
    }
    format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">{body}</svg>"#)
        .into_bytes()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    #[test]
    fn random_shapes_give_a_valid_map_and_watertight_parts(
        shapes in prop::collection::vec(shape(), 1..6)
    ) {
        let bytes = svg(&shapes);
        let mut pipeline = match Job::svg(bytes.clone()).pipeline() {
            Ok(pipeline) => pipeline,
            // Every shape can land outside the view box.
            Err(step_studio_domain::Error::InvalidInput(_)) => return Ok(()),
            Err(e) => panic!("{e}: {}", String::from_utf8_lossy(&bytes)),
        };
        let art = pipeline.vector_art().unwrap().clone();
        shape_flattener::check(&art, &FlattenSettings::SVG, "random shapes");
        let model = pipeline.mesh().unwrap().clone();
        assert_model_watertight(&model);
        let options = ExportOptions { name: "shapes".into(), thumbnail: None };
        let once = pipeline.export("3mf-bambu", &options).unwrap();
        let again = Job::svg(bytes).pipeline().unwrap().export("3mf-bambu", &options).unwrap();
        prop_assert!(once == again, "the same SVG must give the same file");
    }
}
