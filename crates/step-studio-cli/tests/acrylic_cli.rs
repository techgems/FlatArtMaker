//! The acrylic command (`specs/acrylic-flat-to-paint.md`, "From an SVG",
//! "Outputs"): every SVG in `fixtures/acrylic/` through the CLI's acrylic
//! pipeline, to 3MF for both slicers and STEP, or to its refusal.
//!
//! The outputs are recorded in `fixtures/acrylic/expected/`; re-record with
//! `UPDATE_GOLDEN=1 cargo test -p step-studio-cli --test acrylic_cli`,
//! which also writes the files to `target/golden/` for a slicer check.

use std::fmt::Write;
use std::path::PathBuf;
use std::process::Command;
use step_studio_cli::{AcrylicJob, AcrylicPipeline};
use step_studio_domain::{ExportOptions, PartKind, Rgb, Role, Verdict};
use step_studio_pipelines::THUMBNAIL_SIDE;
use step_studio_ports::testkit::mesh::signed_volume;

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/acrylic");

/// Every fixture's name, sorted.
fn fixtures() -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(FIXTURES)
        .unwrap()
        .filter_map(|e| {
            let path = e.unwrap().path();
            (path.extension()? == "svg").then(|| path.file_stem().unwrap().to_string_lossy().into())
        })
        .collect();
    names.sort();
    names
}

fn svg(name: &str) -> Vec<u8> {
    let path = format!("{FIXTURES}/{name}.svg");
    std::fs::read(&path).expect(&path)
}

/// 64-bit FNV-1a: small, stable and good enough to notice any change.
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, &b| {
        (hash ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// The three downloads, by file extension, as the CLI writes them.
fn downloads(
    name: &str,
    pipeline: &mut AcrylicPipeline,
) -> Result<Vec<(&'static str, Vec<u8>)>, String> {
    let fail = |e: step_studio_domain::Error| e.to_string();
    pipeline.check_gaps().map_err(fail)?;
    let with_thumbnail = ExportOptions {
        name: name.into(),
        thumbnail: Some(pipeline.thumbnail(THUMBNAIL_SIDE).map_err(fail)?),
    };
    let step = ExportOptions {
        name: name.into(),
        thumbnail: None,
    };
    Ok(vec![
        (
            "prusa.3mf",
            pipeline
                .export("3mf-prusa", &with_thumbnail)
                .map_err(fail)?,
        ),
        (
            "bambu.3mf",
            pipeline
                .export("3mf-bambu", &with_thumbnail)
                .map_err(fail)?,
        ),
        ("step", pipeline.export("step", &step).map_err(fail)?),
    ])
}

/// The run's outcome as text, and the files it wrote.
fn summarise(name: &str) -> (String, Vec<(&'static str, Vec<u8>)>) {
    let mut pipeline = match AcrylicJob::svg(svg(name)).pipeline() {
        Ok(pipeline) => pipeline,
        Err(e) => return (format!("refused: {e}\n"), vec![]),
    };
    let mut summary = String::new();
    let files = match downloads(name, &mut pipeline) {
        Ok(files) => files,
        Err(e) => return (format!("refused: {e}\n"), vec![]),
    };
    let inventory = pipeline.inventory().unwrap();
    let _ = writeln!(
        summary,
        "colours {}  {}",
        inventory.colours.len(),
        match (inventory.verdict, inventory.black_and_white) {
            (Verdict::NeedsChoice, _) => "suggestions used, warning",
            (Verdict::Ready, true) => "ready",
            (Verdict::Ready, false) => "ready, warning",
        }
    );
    for (extension, bytes) in &files {
        let _ = writeln!(
            summary,
            "{extension:<10} {:>9} bytes  fnv1a {:016x}",
            bytes.len(),
            fnv1a(bytes)
        );
    }
    let mesh = pipeline.mesh().unwrap();
    for part in &mesh.parts {
        let _ = writeln!(
            summary,
            "{:<6} {:<6} slot {}  {:>6} triangles  {:>12.3} mm³",
            match part.kind {
                PartKind::Base => "base",
                PartKind::Colour => "colour",
            },
            mesh.part_name(part).unwrap(),
            mesh.slot(part).unwrap().get(),
            part.mesh.triangles.len(),
            signed_volume(&part.mesh),
        );
    }
    (summary, files)
}

/// Compares `summary` with the recorded one, or records it.
fn check_golden(case: &str, summary: &str, files: &[(&str, Vec<u8>)]) -> Option<String> {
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
        return None;
    }
    let expected = std::fs::read_to_string(&expected_path).unwrap_or_default();
    if expected.replace("\r\n", "\n") == summary {
        return None;
    }
    write_files();
    Some(format!(
        "{case}: outputs differ from {}.\nExpected:\n{expected}\nActual:\n{summary}",
        expected_path.display()
    ))
}

#[test]
fn every_fixture_matches_its_recorded_outputs() {
    let names = fixtures();
    assert!(names.len() >= 20, "{names:?}");
    let failures: Vec<String> = names
        .iter()
        .filter_map(|name| {
            let (summary, files) = summarise(name);
            check_golden(name, &summary, &files)
        })
        .collect();
    assert!(
        failures.is_empty(),
        "{}\nThe actual files are in target/golden. If the change is intended, re-record \
         with UPDATE_GOLDEN=1 cargo test -p step-studio-cli --test acrylic_cli",
        failures.join("\n")
    );
}

#[test]
fn the_same_fixture_gives_the_same_bytes() {
    let (first, files) = summarise("navy-on-cream");
    assert!(!files.is_empty(), "{first}");
    assert_eq!(summarise("navy-on-cream"), (first, files));
}

#[test]
fn roles_set_on_the_command_line_override_the_suggestions() {
    let red = Rgb { r: 255, g: 0, b: 0 };
    let job = AcrylicJob {
        roles: vec![(red, Role::Lines)],
        ..AcrylicJob::svg(svg("four-colours"))
    };
    let mut pipeline = job.pipeline().unwrap();
    let inventory = pipeline.inventory().unwrap();
    let red_row = inventory.colours.iter().find(|c| c.display == red).unwrap();
    assert_eq!(
        (red_row.suggested, red_row.chosen),
        (Role::Base, Role::Lines)
    );

    let lime = Rgb { r: 0, g: 255, b: 0 };
    let job = AcrylicJob {
        roles: vec![(lime, Role::Base)],
        ..AcrylicJob::svg(svg("four-colours"))
    };
    let refused = job.pipeline().err().unwrap().to_string();
    assert!(refused.contains("no colour #00ff00"), "{refused}");
}

#[test]
fn heights_size_and_holes_reach_the_model() {
    let job = AcrylicJob {
        base: 1.0,
        lines: 0.6,
        size_x: 50.0,
        fill_base_holes: false,
        ..AcrylicJob::svg(svg("closed-ring"))
    };
    let settings = job.pipeline().unwrap().settings().unwrap().clone();
    assert_eq!(settings.base_height.get().0, 1.0);
    assert_eq!(settings.line_height.get().0, 0.6);
    assert!(!settings.fill_base_holes);
    let too_thin = AcrylicJob {
        base: 0.5,
        ..AcrylicJob::svg(svg("closed-ring"))
    };
    let refused = too_thin.pipeline().err().unwrap().to_string();
    assert!(refused.contains("base height"), "{refused}");
}

fn stepstudio(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_stepstudio"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn the_binary_writes_what_the_pipeline_gives() {
    let dir = std::env::temp_dir().join("step-studio-cli-acrylic");
    std::fs::create_dir_all(&dir).unwrap();
    let input = format!("{FIXTURES}/navy-on-cream.svg");
    let (_, files) = summarise("navy-on-cream");
    for (args, extension) in [
        (vec!["--slicer", "prusa"], "prusa.3mf"),
        (vec!["--slicer", "bambu"], "bambu.3mf"),
        (vec![], "step"),
    ] {
        let file = if extension == "step" {
            "out.step"
        } else {
            "out.3mf"
        };
        let out = dir.join(file);
        let mut all = vec!["acrylic", &input, out.to_str().unwrap(), "-q"];
        all.extend(args);
        let run = stepstudio(&all);
        assert!(
            run.status.success(),
            "{}",
            String::from_utf8_lossy(&run.stderr)
        );
        let warning = String::from_utf8_lossy(&run.stderr);
        assert!(warning.contains("#1a2b6e  lines"), "{warning}");
        let expected = &files.iter().find(|(e, _)| *e == extension).unwrap().1;
        let written = std::fs::read(&out).unwrap();
        assert!(written == *expected, "{extension}");
        std::fs::remove_file(out).unwrap();
    }
}

#[test]
fn the_binary_refuses_what_it_cant_build_saying_why() {
    let out = std::env::temp_dir().join("step-studio-cli-acrylic-refused.3mf");
    let gap = format!("{FIXTURES}/gap-3px.svg");
    let ring = format!("{FIXTURES}/closed-ring.svg");
    let equal = format!("{FIXTURES}/equal-lightness.svg");
    let out = out.to_str().unwrap();
    for (args, message) in [
        (
            vec!["acrylic", &equal, out, "--slicer", "prusa"],
            "Set one with --lines",
        ),
        (
            vec!["acrylic", "art.png", out, "--slicer", "prusa"],
            "is not an SVG",
        ),
        (
            vec!["acrylic", &gap, out, "--slicer", "prusa"],
            "don't close",
        ),
        (vec!["acrylic", &ring, out], "needs --slicer"),
        (
            vec!["acrylic", &ring, "out.obj"],
            "must end in .3mf or .step",
        ),
    ] {
        let run = stepstudio(&args);
        assert!(!run.status.success(), "{args:?}");
        let stderr = String::from_utf8_lossy(&run.stderr);
        assert!(stderr.contains(message), "{args:?}: {stderr}");
        assert!(!std::path::Path::new(out).exists(), "nothing is written");
    }
}
