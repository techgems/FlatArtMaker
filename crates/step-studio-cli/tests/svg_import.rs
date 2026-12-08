//! SVG input (SPEC "SVG input" in `specs/flat-art.md`) through the whole
//! wired pipeline.
//!
//! - **Dragonite** (`fixtures/dragonite/`), the reference file: an Affinity
//!   Designer export whose colours fill an outline's holes, with edges up
//!   to 0.002 px apart, and 10 red shapes clipped out of sight. Its
//!   outputs are recorded in `fixtures/dragonite/expected/`; re-record with `UPDATE_GOLDEN=1 cargo test -p step-studio-cli --test svg_import`.
//! - The app's own SVG export, imported again.
//! - Small hand-written SVGs: overlaps, holes, transforms, hidden content
//!   and content that can't be printed.

use std::fmt::Write;
use std::path::PathBuf;
use step_studio_cli::{FlatArtPipeline, Job};
use step_studio_domain::settings::FlattenSettings;
use step_studio_domain::{Error, ExportOptions, MeshModel, PartKind, Rgb};
use step_studio_ports::SAME_COLOUR_MAX;
use step_studio_ports::testkit::border_map::face_area;
use step_studio_ports::testkit::mesh::{assert_model_watertight, signed_volume};
use step_studio_ports::testkit::shape_flattener;
use step_studio_step_truck::check;

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures");

fn dragonite() -> Job {
    let path = format!("{FIXTURES}/dragonite/dragonite-colored.svg");
    Job::svg(std::fs::read(path).expect("fixtures/dragonite/dragonite-colored.svg"))
}

fn svg(body: &str) -> Job {
    Job::svg(
        format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">{body}</svg>"#)
            .into_bytes(),
    )
}

fn options(name: &str, pipeline: &mut FlatArtPipeline) -> ExportOptions {
    ExportOptions {
        name: name.into(),
        thumbnail: Some(pipeline.thumbnail(256).unwrap()),
    }
}

/// 64-bit FNV-1a: small, stable and good enough to notice any change.
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Each output colour's share of the art's area, by display colour, with
/// its face count; sorted by colour.
fn shares(pipeline: &mut FlatArtPipeline) -> Vec<(Rgb, usize, f64)> {
    let map = pipeline.border_map().unwrap().clone();
    let palette = pipeline.mapped().unwrap().palette.clone();
    let total: f64 = map.faces.iter().map(|f| face_area(&map, f)).sum();
    let mut out: Vec<(Rgb, usize, f64)> = Vec::new();
    for face in &map.faces {
        let rgb = palette.get(face.colour).unwrap().display;
        let share = face_area(&map, face) / total;
        match out.iter_mut().find(|e| e.0 == rgb) {
            Some(e) => {
                e.1 += 1;
                e.2 += share;
            }
            None => out.push((rgb, 1, share)),
        }
    }
    out.sort_by_key(|e| (e.0.r, e.0.g, e.0.b));
    out
}

fn assert_same_shares(a: &[(Rgb, usize, f64)], b: &[(Rgb, usize, f64)], case: &str) {
    assert_eq!(a.len(), b.len(), "{case}: colours {a:?} vs {b:?}");
    for (x, y) in a.iter().zip(b) {
        assert_eq!((x.0, x.1), (y.0, y.1), "{case}: colour and face count");
        assert!(
            (x.2 - y.2).abs() < 1e-3,
            "{case}: {:?} covers {} vs {}",
            x.0,
            x.2,
            y.2
        );
    }
}

/// Reads the STEP back: every body a closed solid, one component per mesh
/// part under a root named `name`, and one body per area of each colour.
fn check_step(pipeline: &mut FlatArtPipeline, name: &str, bytes: &[u8]) {
    let summary = check::check(std::str::from_utf8(bytes).unwrap()).unwrap();
    let model = pipeline.mesh().unwrap().clone();
    let mut products = vec![name.to_owned()];
    products.extend(
        model
            .parts
            .iter()
            .map(|p| model.part_name(p).unwrap().to_owned()),
    );
    assert_eq!(summary.products, products);
    let faces = pipeline.border_map().unwrap().faces.clone();
    let mut rest = summary.bodies.as_slice();
    for part in &model.parts {
        let part_name = model.part_name(part).unwrap();
        let count = rest
            .iter()
            .take_while(|b| {
                *b == part_name
                    || b.strip_prefix(part_name)
                        .and_then(|r| r.strip_prefix('-'))
                        .is_some_and(|n| n.parse::<u32>().is_ok())
            })
            .count();
        rest = &rest[count..];
        let areas = faces.iter().filter(|f| f.colour == part.colour).count();
        match part.kind {
            PartKind::Colour => assert_eq!(count, areas, "{part_name}: one body per area"),
            PartKind::Base => assert!(count >= 1, "{part_name}: one slab per piece of art"),
        }
    }
    assert!(rest.is_empty(), "bodies with no component: {rest:?}");
}

fn summarise(name: &str, pipeline: &mut FlatArtPipeline) -> (String, Vec<(String, Vec<u8>)>) {
    let options = options(name, pipeline);
    let mut summary = String::new();
    let mut files = Vec::new();
    for (id, extension) in [
        ("3mf-prusa", "prusa.3mf"),
        ("3mf-bambu", "bambu.3mf"),
        ("svg", "svg"),
        ("step", "step"),
    ] {
        let bytes = pipeline.export(id, &options).unwrap();
        let _ = writeln!(
            summary,
            "{id:<10} {:>9} bytes  fnv1a {:016x}",
            bytes.len(),
            fnv1a(&bytes)
        );
        files.push((extension.to_owned(), bytes));
    }
    let model: MeshModel = pipeline.mesh().unwrap().clone();
    for part in &model.parts {
        let _ = writeln!(
            summary,
            "{:<6} {:<14} slot {:>2}  {:>7} triangles  {:>12.3} mm³",
            match part.kind {
                PartKind::Base => "base",
                PartKind::Colour => "colour",
            },
            model.part_name(part).unwrap(),
            model.slot(part).unwrap().get(),
            part.mesh.triangles.len(),
            signed_volume(&part.mesh),
        );
    }
    (summary, files)
}

/// Compares `summary` with the recorded one, or records it.
fn check_golden(dir: &str, case: &str, summary: &str, files: &[(String, Vec<u8>)]) {
    let expected_path = PathBuf::from(format!("{FIXTURES}/{dir}/expected/{case}.txt"));
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::create_dir_all(expected_path.parent().unwrap()).unwrap();
        std::fs::write(&expected_path, summary).unwrap();
        return;
    }
    let expected = std::fs::read_to_string(&expected_path).unwrap_or_default();
    if expected.replace("\r\n", "\n") != summary {
        let out = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/golden"));
        std::fs::create_dir_all(&out).unwrap();
        for (extension, bytes) in files {
            std::fs::write(out.join(format!("{dir}-{case}.{extension}")), bytes).unwrap();
        }
        panic!(
            "{dir} {case}: outputs differ from {}.\nExpected:\n{expected}\nActual:\n{summary}\n\
             The actual files are in {}. If the change is intended, re-record with \
             UPDATE_GOLDEN=1 cargo test -p step-studio-cli --test svg_import",
            expected_path.display(),
            out.display()
        );
    }
}

#[test]
fn dragonite_keeps_its_13_visible_colours() {
    let mut pipeline = dragonite().pipeline().unwrap();
    let art = pipeline.vector_art().unwrap().clone();
    shape_flattener::check(&art, &FlattenSettings::SVG, "dragonite");
    assert_eq!(art.fills.len(), 13, "13 visible fills: {:?}", art.fills);
    assert!(
        !art.fills.contains(&Rgb { r: 255, g: 0, b: 0 }),
        "the clipped-away red must not be a colour"
    );
    // Every fill starts as its own output colour.
    assert_eq!(pipeline.mapped().unwrap().palette.colours().len(), 13);
    let model = pipeline.mesh().unwrap().clone();
    assert_model_watertight(&model);
    let (summary, files) = summarise("dragonite", &mut pipeline);
    let (_, step) = files.iter().find(|(e, _)| e == "step").unwrap();
    check_step(&mut pipeline, "dragonite", step);
    check_golden("dragonite", "defaults", &summary, &files);
}

#[test]
fn a_lower_colour_count_merges_the_closest_colours() {
    let job = Job {
        output_colours: Some(5),
        ..dragonite()
    };
    let mut pipeline = job.pipeline().unwrap();
    assert_eq!(pipeline.mapped().unwrap().palette.colours().len(), 5);
    assert_model_watertight(&pipeline.mesh().unwrap().clone());

    // A count above the colours the SVG has keeps every colour.
    let job = Job {
        output_colours: Some(16),
        ..dragonite()
    };
    let mut pipeline = job.pipeline().unwrap();
    assert_eq!(pipeline.mapped().unwrap().palette.colours().len(), 13);
}

#[test]
fn the_apps_own_svg_comes_back_the_same() {
    let mut first = dragonite().pipeline().unwrap();
    let options = options("dragonite", &mut first);
    let exported = first.export("svg", &options).unwrap();
    let mut imported = Job::svg(exported).pipeline().unwrap();
    assert_same_shares(&shares(&mut first), &shares(&mut imported), "import");
    assert_model_watertight(&imported.mesh().unwrap().clone());

    // And exporting the import gives the same again.
    let options = self::options("dragonite", &mut imported);
    let again = imported.export("svg", &options).unwrap();
    let mut twice = Job::svg(again).pipeline().unwrap();
    assert_same_shares(&shares(&mut imported), &shares(&mut twice), "re-import");
}

#[test]
fn overlaps_holes_and_transforms() {
    let job = svg(r##"
        <g transform="translate(10 10) scale(1.5)">
          <rect width="40" height="40" fill="#1060ff"/>
          <circle cx="20" cy="20" r="12" fill="#ffcc00"/>
          <path d="M14 14H26V26H14Z M17 17V23H23V17Z" fill="#ff3300" fill-rule="evenodd"/>
        </g>
        <rect x="75" y="80" width="15" height="15" fill="#1060ff" transform="rotate(15 82.5 87.5)"/>
        <rect x="90" y="0" width="30" height="10" fill="#ffcc00"/>
    "##);
    let mut pipeline = job.pipeline().unwrap();
    let art = pipeline.vector_art().unwrap().clone();
    shape_flattener::check(&art, &FlattenSettings::SVG, "overlaps");
    assert_eq!(art.fills.len(), 3);
    let faces = |n: u16| art.borders.faces.iter().filter(|f| f.colour.0 == n).count();
    assert_eq!(faces(0), 2, "the big square and the rotated one");
    assert_eq!(
        faces(1),
        3,
        "round the red square, through its hole, and the part inside the view box"
    );
    let k = 1024.0 / 100.0;
    let yellow: f64 = art
        .borders
        .faces
        .iter()
        .filter(|f| f.colour.0 == 1)
        .map(|f| face_area(&art.borders, f))
        .sum::<f64>()
        / (k * k);
    // The circle less the red square's ring, plus 10 × 10 inside the view box.
    let shown = std::f64::consts::PI * 18.0 * 18.0 - (18.0 * 18.0 - 9.0 * 9.0) + 100.0;
    // `face_area` measures curves as 16-point polylines: a little short.
    assert!(
        (yellow - shown).abs() < 0.005 * shown,
        "yellow covers {yellow}, expected {shown}"
    );
    let model = pipeline.mesh().unwrap().clone();
    assert_model_watertight(&model);
    let options = options("overlaps", &mut pipeline);
    let step = pipeline.export("step", &options).unwrap();
    check_step(&mut pipeline, "overlaps", &step);
}

#[test]
fn hidden_content_is_ignored() {
    let job = svg(r##"
        <clipPath id="far"><rect x="90" y="90" width="5" height="5"/></clipPath>
        <rect x="10" y="10" width="20" height="20" fill="#00ff00"/>
        <rect x="0" y="0" width="40" height="40" fill="#0000ff"/>
        <rect x="30" y="30" width="20" height="20" fill="#ff0000"/>
        <rect x="0" y="0" width="40" height="40" fill="#ffff00" clip-path="url(#far)"/>
        <rect x="60" y="60" width="10" height="10" fill="#ff00ff" display="none"/>
        <rect x="60" y="60" width="10" height="10" fill="#00ffff" visibility="hidden"/>
        <rect x="60" y="60" width="10" height="10" fill="#888888" opacity="0"/>
    "##);
    let mut pipeline = job.pipeline().unwrap();
    let art = pipeline.vector_art().unwrap().clone();
    assert_eq!(
        art.fills,
        [Rgb { r: 0, g: 0, b: 255 }, Rgb { r: 255, g: 0, b: 0 }],
        "the green is covered and the rest hidden"
    );
    let area = |n: u16| -> f64 {
        art.borders
            .faces
            .iter()
            .filter(|f| f.colour.0 == n)
            .map(|f| face_area(&art.borders, f))
            .sum()
    };
    let k = (1024.0f64 / 100.0).powi(2);
    assert!(
        (area(0) / k - 1500.0).abs() < 0.1,
        "blue, less red's corner"
    );
    assert!(
        (area(1) / k - 400.0).abs() < 0.1,
        "red, partly covering blue"
    );
    let bounds = pipeline.bounds().unwrap();
    assert_eq!(
        (bounds.x, bounds.y, bounds.width, bounds.height),
        (0, 0, 512, 512),
        "hidden shapes don't widen the art"
    );
}

#[test]
fn content_that_cant_be_printed_is_refused() {
    for (case, body) in [
        ("text", r#"<text x="10" y="10">Hi</text>"#),
        (
            "gradient",
            r#"<linearGradient id="g"><stop offset="0" stop-color="red"/><stop offset="1" stop-color="blue"/></linearGradient><rect width="5" height="5" fill="url(#g)"/>"#,
        ),
        (
            "opacity",
            r#"<rect width="5" height="5" fill="red" opacity="0.5"/>"#,
        ),
        ("nothing", r#"<rect width="5" height="5" fill="none"/>"#),
    ] {
        let result = svg(body).pipeline();
        assert!(
            matches!(result, Err(Error::InvalidInput(_))),
            "{case}: expected InvalidInput, got {:?}",
            result.err()
        );
    }
}

/// Each mesh part's colour and slot, in palette order, and that the slots
/// run 1, 2, 3, … over the colour parts.
fn colour_slots(model: &MeshModel) -> Vec<u16> {
    model
        .parts
        .iter()
        .filter(|p| p.kind == PartKind::Colour)
        .map(|p| model.slot(p).unwrap().get())
        .collect()
}

/// Two traced SVGs, imperfect on purpose (task 25): each real colour is many
/// fills a few units apart, and Charmander has a lens of no area pinched off
/// a wide face. Both build, with one output colour per real colour.
#[test]
fn traced_svgs_give_one_colour_per_real_colour() {
    for (name, colours) in [("charmander", 14), ("gyarados", 9)] {
        let path = format!("{FIXTURES}/{name}/{name}.svg");
        let mut pipeline = Job::svg(std::fs::read(&path).expect(&path))
            .pipeline()
            .unwrap();
        let art = pipeline.vector_art().unwrap().clone();
        shape_flattener::check(&art, &FlattenSettings::SVG, name);
        let detected = pipeline.detection().unwrap().palette.clone();
        assert_eq!(
            detected.colours().len(),
            colours,
            "{name}: detected colours"
        );
        for (i, a) in detected.colours().iter().enumerate() {
            for b in &detected.colours()[i + 1..] {
                let d = a.colour.delta_e(b.colour).0;
                assert!(d > SAME_COLOUR_MAX, "{name}: two colours only {d} ΔE apart");
            }
        }
        let black = detected
            .colours()
            .iter()
            .filter(|c| c.colour.l() == 0.0)
            .count();
        assert_eq!(black, 1, "{name}: every near black is one black");
        assert_eq!(
            pipeline.mapped().unwrap().palette.colours().len(),
            colours,
            "{name}: detected colours are the output colours"
        );
        let model = pipeline.mesh().unwrap().clone();
        assert_model_watertight(&model);
        assert_eq!(
            colour_slots(&model),
            (1..=colours as u16).collect::<Vec<_>>()
        );
        let (summary, files) = summarise(name, &mut pipeline);
        let (_, step) = files.iter().find(|(e, _)| e == "step").unwrap();
        check_step(&mut pipeline, name, step);
        check_golden(name, "defaults", &summary, &files);
    }
}

/// Magikarp's outline and fill share a curve, drawn in opposite directions.
/// Cutting it left specks of curve, one running backwards: a spike of no
/// width, which the mesh couldn't fill.
#[test]
fn shared_edges_leave_no_spikes() {
    let path = format!("{FIXTURES}/magikarp/magikarp.svg");
    let mut pipeline = Job::svg(std::fs::read(&path).expect(&path))
        .pipeline()
        .unwrap();
    let art = pipeline.vector_art().unwrap().clone();
    shape_flattener::check(&art, &FlattenSettings::SVG, "magikarp");
    assert_model_watertight(pipeline.mesh().unwrap());
}

/// An SVG has no colour limit: with no colour count set, every colour is kept.
#[test]
fn an_svg_can_have_more_than_16_colours() {
    // 20 squares in a row, each a clearly different colour.
    let body: String = (0..20)
        .map(|i| {
            let (r, g, b) = match i % 4 {
                0 => (255 - 12 * i, 20 * (i / 4), 0),
                1 => (0, 255 - 12 * i, 20 * (i / 4)),
                2 => (20 * (i / 4), 0, 255 - 12 * i),
                _ => (12 * i, 12 * i, 12 * i),
            };
            format!(
                r#"<rect x="{}" y="0" width="5" height="5" fill="rgb({r},{g},{b})"/>"#,
                5 * i
            )
        })
        .collect();
    let mut pipeline = svg(&body).pipeline().unwrap();
    assert_eq!(pipeline.vector_art().unwrap().fills.len(), 20);
    assert_eq!(pipeline.mapped().unwrap().palette.colours().len(), 20);
    let model = pipeline.mesh().unwrap().clone();
    assert_model_watertight(&model);
    assert_eq!(colour_slots(&model), (1..=20).collect::<Vec<_>>());
    let options = options("twenty", &mut pipeline);
    for id in ["3mf-prusa", "3mf-bambu", "svg"] {
        pipeline.export(id, &options).unwrap();
    }
    let step = pipeline.export("step", &options).unwrap();
    check_step(&mut pipeline, "twenty", &step);
}

/// Fills that look the same are one colour wherever they are; close but
/// different colours stay apart.
#[test]
fn separate_areas_of_one_colour_are_one_colour() {
    let job = svg(r##"
        <rect x="0" y="0" width="20" height="20" fill="#3a86be"/>
        <rect x="40" y="0" width="20" height="20" fill="#ff0000"/>
        <rect x="80" y="0" width="20" height="20" fill="#3b87bf"/>
        <rect x="0" y="40" width="20" height="20" fill="#000000"/>
        <rect x="40" y="40" width="20" height="20" fill="#070402"/>
        <rect x="0" y="80" width="20" height="20" fill="#616c3b"/>
        <rect x="40" y="80" width="20" height="20" fill="#496f4f"/>
    "##);
    let mut pipeline = job.pipeline().unwrap();
    assert_eq!(pipeline.vector_art().unwrap().fills.len(), 7);
    // Blue, red, black, olive and green.
    let palette = pipeline.mapped().unwrap().palette.clone();
    assert_eq!(palette.colours().len(), 5, "{palette:?}");
    let model = pipeline.mesh().unwrap().clone();
    assert_model_watertight(&model);
    let colour_parts = model
        .parts
        .iter()
        .filter(|p| p.kind == PartKind::Colour)
        .count();
    assert_eq!(colour_parts, 5, "one part per colour");
    let map = pipeline.border_map().unwrap().clone();
    let mut faces: Vec<usize> = palette
        .colours()
        .iter()
        .map(|c| map.faces.iter().filter(|f| f.colour == c.id).count())
        .collect();
    faces.sort_unstable();
    assert_eq!(
        faces,
        [1, 1, 1, 2, 2],
        "the two blues and the two blacks are one colour each"
    );
}
