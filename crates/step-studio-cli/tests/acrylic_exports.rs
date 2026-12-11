//! The acrylic applet's model and downloads (`specs/acrylic-flat-to-paint.md`,
//! "Output model", "Outputs"), on the hand-made SVGs in `fixtures/acrylic/`:
//! a white base from 0 to B under the whole art, and black lines from B to
//! B + C. Built by flat art's mesh builder and exporters.
//!
//! The outputs are recorded in `fixtures/acrylic/expected/`; re-record with
//! `UPDATE_GOLDEN=1 cargo test -p step-studio-cli --test acrylic_exports`,
//! which also writes the files to `target/golden/` for a slicer check.

use std::fmt::Write;
use std::io::{Cursor, Read};
use std::path::PathBuf;
use step_studio_3mf::{BambuDialect, PrusaDialect, ThreeMfExporter};
use step_studio_cli::Job;
use step_studio_domain::{
    AcrylicSettings, ColourRoles, ExportOptions, MeshModel, MeshPart, PartKind, Role, VectorModel,
};
use step_studio_mesh::Extruder;
use step_studio_pipelines::acrylic::colours::{inventory, recolour};
use step_studio_pipelines::acrylic::model::{mesh_settings, vector_model};
use step_studio_ports::testkit::mesh::{assert_model_watertight, signed_volume};
use step_studio_ports::{Exporter, MeshBuilder};
use step_studio_step_truck::{StepExporter, check};
use step_studio_tri_itriangle::ITriangulator;
use step_studio_vector::InHouseVectorStages;

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/acrylic");

/// Task 33's fixtures the colour stage reads with no choice, and task 47's
/// black-only ring.
const READY: [&str; 5] = [
    "black-and-white",
    "grey-on-white",
    "navy-on-cream",
    "one-colour",
    "closed-ring",
];

/// The acrylic model of fixture `name`, with flat art's defaults for the
/// art's size and the applet's for the rest.
fn model(name: &str, fill_base_holes: bool) -> (VectorModel, AcrylicSettings) {
    let path = format!("{FIXTURES}/{name}.svg");
    let mut pipeline = Job::svg(std::fs::read(&path).expect(&path))
        .pipeline()
        .expect(name);
    let art = pipeline.vector_art().unwrap().clone();
    let palette = pipeline.detection().unwrap().palette.clone();
    let inventory = inventory(&palette, &ColourRoles::default()).expect(name);
    let borders = recolour(&InHouseVectorStages, &art, &inventory).expect(name);
    let mut settings = AcrylicSettings::with_defaults(pipeline.settings().unwrap().scale);
    settings.fill_base_holes = fill_base_holes;
    (vector_model(borders, &settings), settings)
}

fn mesh(model: &VectorModel, settings: &AcrylicSettings) -> MeshModel {
    Extruder
        .build(model, &mesh_settings(settings), &ITriangulator)
        .unwrap()
}

fn options(name: &str) -> ExportOptions {
    ExportOptions {
        name: name.into(),
        thumbnail: None,
    }
}

fn part(mesh: &MeshModel, kind: PartKind) -> &MeshPart {
    mesh.parts.iter().find(|p| p.kind == kind).unwrap()
}

/// The lowest and highest z of `part`.
fn z_range(part: &MeshPart) -> (f64, f64) {
    let z = part.mesh.vertices.iter().map(|v| v.z.0);
    let low = z.clone().fold(f64::INFINITY, f64::min);
    (low, z.fold(f64::NEG_INFINITY, f64::max))
}

/// The 3MF's slicer config, as text.
fn config(bytes: &[u8], path: &str) -> String {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
    let mut text = String::new();
    archive
        .by_name(path)
        .unwrap()
        .read_to_string(&mut text)
        .unwrap();
    text
}

/// 64-bit FNV-1a: small, stable and good enough to notice any change.
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, &b| {
        (hash ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// The three downloads of `model`, by exporter id and file extension.
fn exports(name: &str, model: &VectorModel, mesh: &MeshModel) -> Vec<(&'static str, Vec<u8>)> {
    let options = options(name);
    vec![
        (
            "prusa.3mf",
            ThreeMfExporter::new(Box::new(PrusaDialect))
                .export(mesh, &options)
                .unwrap(),
        ),
        (
            "bambu.3mf",
            ThreeMfExporter::new(Box::new(BambuDialect))
                .export(mesh, &options)
                .unwrap(),
        ),
        ("step", StepExporter.export(model, &options).unwrap()),
    ]
}

fn summarise(files: &[(&str, Vec<u8>)], mesh: &MeshModel) -> String {
    let mut summary = String::new();
    for (extension, bytes) in files {
        let _ = writeln!(
            summary,
            "{extension:<10} {:>9} bytes  fnv1a {:016x}",
            bytes.len(),
            fnv1a(bytes)
        );
    }
    for part in &mesh.parts {
        let (low, high) = z_range(part);
        let _ = writeln!(
            summary,
            "{:<6} slot {}  z {low:.2}-{high:.2}  {:>6} triangles  {:>12.3} mm³",
            mesh.part_name(part).unwrap(),
            mesh.slot(part).unwrap().get(),
            part.mesh.triangles.len(),
            signed_volume(&part.mesh),
        );
    }
    summary
}

/// Compares `summary` with the recorded one, or records it.
fn check_golden(case: &str, summary: &str, files: &[(&str, Vec<u8>)]) {
    let expected_path = PathBuf::from(format!("{FIXTURES}/expected/{case}.txt"));
    let out = PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/golden"));
    let write_files = || {
        std::fs::create_dir_all(&out).unwrap();
        for (extension, bytes) in files {
            std::fs::write(out.join(format!("acrylic-{case}.{extension}")), bytes).unwrap();
        }
    };
    if std::env::var_os("UPDATE_GOLDEN").is_some() {
        std::fs::create_dir_all(expected_path.parent().unwrap()).unwrap();
        std::fs::write(&expected_path, summary).unwrap();
        write_files();
        return;
    }
    let expected = std::fs::read_to_string(&expected_path).unwrap_or_default();
    if expected.replace("\r\n", "\n") != summary {
        write_files();
        panic!(
            "acrylic {case}: outputs differ from {}.\nExpected:\n{expected}\nActual:\n{summary}\n\
             The actual files are in {}. If the change is intended, re-record with \
             UPDATE_GOLDEN=1 cargo test -p step-studio-cli --test acrylic_exports",
            expected_path.display(),
            out.display()
        );
    }
}

#[test]
fn every_fixture_has_a_base_and_lines_and_nothing_else() {
    for name in READY {
        let (model, settings) = model(name, true);
        let mesh = mesh(&model, &settings);
        assert_model_watertight(&mesh);
        let parts: Vec<_> = mesh
            .parts
            .iter()
            .map(|p| (mesh.part_name(p).unwrap(), mesh.slot(p).unwrap().get()))
            .collect();
        assert_eq!(parts, [("Base", 1), ("Lines", 2)], "{name}");
        assert_eq!(
            part(&mesh, PartKind::Base).colour,
            Role::Base.output_colour()
        );
        assert_eq!(
            part(&mesh, PartKind::Colour).colour,
            Role::Lines.output_colour()
        );

        let (b, c) = (settings.base_height.get().0, settings.line_height.get().0);
        let near = |(low, high): (f64, f64), want: (f64, f64)| {
            (low - want.0).abs() < 1e-9 && (high - want.1).abs() < 1e-9
        };
        let base = z_range(part(&mesh, PartKind::Base));
        let lines = z_range(part(&mesh, PartKind::Colour));
        assert!(near(base, (0.0, b)), "{name}: base z {base:?}");
        assert!(near(lines, (b, b + c)), "{name}: lines z {lines:?}");
    }
}

#[test]
fn white_faces_add_no_triangles() {
    for name in ["black-and-white", "navy-on-cream"] {
        let (mut model, settings) = model(name, true);
        let acrylic = mesh(&model, &settings);
        model.extrusion.base_colour_layer = true;
        let flat_art = mesh(&model, &settings);
        assert_eq!(flat_art.parts.len(), 3, "{name}: flat art raises white");
        assert_eq!(
            acrylic.parts,
            flat_art.parts[..1]
                .iter()
                .chain(&flat_art.parts[2..])
                .cloned()
                .collect::<Vec<_>>(),
            "{name}"
        );
    }
}

#[test]
fn holes_in_the_base_are_filled_unless_turned_off() {
    let volume = |fill| {
        let (model, settings) = model("closed-ring", fill);
        signed_volume(&part(&mesh(&model, &settings), PartKind::Base).mesh)
    };
    let (filled, open) = (volume(true), volume(false));
    let lines = {
        let (model, settings) = model("closed-ring", true);
        let mesh = mesh(&model, &settings);
        signed_volume(&part(&mesh, PartKind::Colour).mesh) / settings.line_height.get().0
            * settings.base_height.get().0
    };
    assert!(
        (open - lines).abs() < 1e-6 * lines,
        "open base is the lines' outline: {open} vs {lines}"
    );
    assert!(filled > 2.0 * open, "filled {filled} vs open {open}");
}

/// A black ring with a black square inside its hole: filled, the base is
/// one slab under both, in the STEP as in the 3MF.
#[test]
fn a_filled_base_covers_art_inside_its_holes() {
    for (fill, bodies) in [(true, 1), (false, 2)] {
        let (model, settings) = model("island-in-ring", fill);
        let step = StepExporter.export(&model, &options("ring")).unwrap();
        let summary = check::check(std::str::from_utf8(&step).unwrap()).unwrap();
        let bases = summary
            .bodies
            .iter()
            .filter(|b| b.starts_with("Base"))
            .count();
        assert_eq!(bases, bodies, "fill {fill}: {:?}", summary.bodies);
        let mesh = mesh(&model, &settings);
        let lines = signed_volume(&part(&mesh, PartKind::Colour).mesh);
        let base = signed_volume(&part(&mesh, PartKind::Base).mesh);
        let (b, c) = (settings.base_height.get().0, settings.line_height.get().0);
        let footprint = base / b;
        if fill {
            assert!(
                footprint > 1.5 * lines / c,
                "fill: {footprint} vs {}",
                lines / c
            );
        } else {
            assert!((footprint - lines / c).abs() < 1e-6 * footprint);
        }
    }
}

#[test]
fn the_3mf_puts_base_on_extruder_1_and_lines_on_extruder_2() {
    let (model, settings) = model("black-and-white", true);
    let mesh = mesh(&model, &settings);
    let files = exports("black-and-white", &model, &mesh);
    let prusa = config(&files[0].1, "Metadata/Slic3r_PE_model.config");
    let volume = |name, extruder| {
        format!(
            "<metadata type=\"volume\" key=\"name\" value=\"{name}\"/>\n   \
             <metadata type=\"volume\" key=\"extruder\" value=\"{extruder}\"/>"
        )
    };
    assert!(prusa.contains(&volume("Base", 1)), "{prusa}");
    assert!(prusa.contains(&volume("Lines", 2)), "{prusa}");
    assert_eq!(prusa.matches("<volume ").count(), 2, "{prusa}");
    let bambu = config(&files[1].1, "Metadata/model_settings.config");
    let part = |id, name, extruder| {
        format!(
            "<part id=\"{id}\" subtype=\"normal_part\">\n   \
             <metadata key=\"name\" value=\"{name}\"/>\n   \
             <metadata key=\"extruder\" value=\"{extruder}\"/>"
        )
    };
    assert!(bambu.contains(&part(1, "Base", 1)), "{bambu}");
    assert!(bambu.contains(&part(2, "Lines", 2)), "{bambu}");
    assert_eq!(bambu.matches("<part ").count(), 2, "{bambu}");
}

#[test]
fn the_step_has_base_and_lines_components_of_closed_solids() {
    for name in READY {
        let (model, settings) = model(name, true);
        let step = StepExporter.export(&model, &options(name)).unwrap();
        let summary = check::check(std::str::from_utf8(&step).unwrap()).expect(name);
        assert_eq!(summary.products, [name, "Base", "Lines"], "{name}");
        let named = |prefix: &str, body: &str| {
            body == prefix
                || body
                    .strip_prefix(prefix)
                    .and_then(|r| r.strip_prefix('-'))
                    .is_some_and(|n| n.parse::<u32>().is_ok())
        };
        let bases = summary
            .bodies
            .iter()
            .take_while(|b| named("Base", b))
            .count();
        let lines = summary.bodies[bases..]
            .iter()
            .take_while(|b| named("Lines", b))
            .count();
        assert!(bases >= 1, "{name}: a base");
        assert_eq!(
            bases + lines,
            summary.bodies.len(),
            "{name}: {:?}",
            summary.bodies
        );
        let areas = model
            .borders
            .faces
            .iter()
            .filter(|f| f.colour == Role::Lines.output_colour())
            .count();
        assert_eq!(lines, areas, "{name}: one body per area of lines");
        let text = std::str::from_utf8(&step).unwrap();
        assert_eq!(
            text.matches("MANIFOLD_SOLID_BREP(").count(),
            summary.bodies.len(),
            "{name}: every body a MANIFOLD_SOLID_BREP"
        );
        let (b, c) = (settings.base_height.get().0, settings.line_height.get().0);
        let (low, high) = summary.bounds;
        assert!(
            low[2].abs() < 1e-6 && (high[2] - (b + c)).abs() < 1e-6,
            "{name}: z {low:?} {high:?}"
        );
    }
}

#[test]
fn the_downloads_match_the_recorded_ones_and_are_deterministic() {
    for name in READY {
        let (model, settings) = model(name, true);
        let mesh = mesh(&model, &settings);
        let files = exports(name, &model, &mesh);
        assert_eq!(files, exports(name, &model, &mesh), "{name}: deterministic");
        check_golden(name, &summarise(&files, &mesh), &files);
    }
}
