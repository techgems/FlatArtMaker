use crate::acrylic_project::AcrylicProject;
use crate::types::Slicer;
use std::path::PathBuf;
use step_studio_cli::AcrylicJob;
use step_studio_domain::{ExportOptions, Role, Verdict};
use step_studio_pipelines::THUMBNAIL_SIDE;

fn fixtures() -> Vec<PathBuf> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/acrylic");
    let mut paths: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "svg"))
        .collect();
    paths.sort();
    paths
}

fn fixture(name: &str) -> Vec<u8> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/acrylic/");
    std::fs::read(format!("{path}{name}.svg")).unwrap()
}

fn loaded(name: &str) -> AcrylicProject {
    let mut project = AcrylicProject::new().unwrap();
    project.load_svg(&fixture(name)).unwrap();
    project
}

/// What the browser gives for each slicer: the bytes, or the error.
fn browser(svg: &[u8]) -> Vec<Result<Vec<u8>, String>> {
    let mut project = AcrylicProject::new().unwrap();
    if let Err(e) = project.load_svg(svg) {
        return vec![Err(e.to_string()); 2];
    }
    [Slicer::Prusa, Slicer::Bambu]
        .map(|slicer| project.export_3mf(slicer, "art").map_err(|e| e.to_string()))
        .to_vec()
}

/// What the CLI's library gives, sized like the browser's default.
fn cli(svg: &[u8]) -> Vec<Result<Vec<u8>, String>> {
    let mut project = AcrylicProject::new().unwrap();
    let size_x = match project.load_svg(svg) {
        Ok(info) => {
            let (x, _) = info
                .settings
                .scale
                .size(info.bounds.width, info.bounds.height);
            x.0
        }
        Err(_) => 100.0,
    };
    let job = AcrylicJob {
        size_x,
        ..AcrylicJob::svg(svg.to_vec())
    };
    let mut pipeline = match job.pipeline() {
        Ok(pipeline) => pipeline,
        Err(e) => return vec![Err(e.to_string()); 2],
    };
    if let Err(e) = pipeline.check_gaps() {
        return vec![Err(e.to_string()); 2];
    }
    ["3mf-prusa", "3mf-bambu"]
        .map(|id| {
            let options = ExportOptions {
                name: "art".into(),
                thumbnail: Some(
                    pipeline
                        .thumbnail(THUMBNAIL_SIDE)
                        .map_err(|e| e.to_string())?,
                ),
            };
            pipeline.export(id, &options).map_err(|e| e.to_string())
        })
        .to_vec()
}

#[test]
fn every_fixture_gives_the_clis_3mf_or_its_refusal() {
    let mut built = 0;
    for path in fixtures() {
        let svg = std::fs::read(&path).unwrap();
        let (got, expected) = (browser(&svg), cli(&svg));
        for (got, expected) in got.iter().zip(&expected) {
            match (got, expected) {
                (Ok(got), Ok(expected)) => {
                    built += 1;
                    assert!(
                        got == expected,
                        "{}: {} vs {} bytes",
                        path.display(),
                        got.len(),
                        expected.len()
                    );
                }
                (Err(got), Err(expected)) => assert_eq!(got, expected, "{}", path.display()),
                _ => panic!(
                    "{}: browser {:?}, CLI {:?}",
                    path.display(),
                    got.as_ref().map(Vec::len),
                    expected.as_ref().map(Vec::len)
                ),
            }
        }
    }
    assert!(built >= 20, "only {built} files built");
}

#[test]
fn loading_builds_nothing_and_says_when_to_ask() {
    let mut project = AcrylicProject::new().unwrap();
    let info = project.load_svg(&fixture("four-colours")).unwrap();
    assert_eq!(info.inventory.verdict, Verdict::NeedsChoice);
    assert!(info.inventory.colours.len() >= 3);
    let (x, y) = info
        .settings
        .scale
        .size(info.bounds.width, info.bounds.height);
    assert!((x.0.max(y.0) - 100.0).abs() < 1e-9, "{x:?} × {y:?}");
    let labels = project.detected_labels().unwrap();
    assert_eq!(labels.len(), (info.width * info.height) as usize);
    assert!(
        labels
            .iter()
            .all(|&l| l == info.outside || usize::from(l) < info.inventory.colours.len())
    );

    let mut project = AcrylicProject::new().unwrap();
    let info = project.load_svg(&fixture("black-and-white")).unwrap();
    assert_eq!(info.inventory.verdict, Verdict::Ready);
    assert!(info.inventory.black_and_white);
}

#[test]
fn roles_for_every_colour_make_the_verdict_ready() {
    let mut project = AcrylicProject::new().unwrap();
    let mut info = project.load_svg(&fixture("four-colours")).unwrap();
    assert_eq!(info.inventory.verdict, Verdict::NeedsChoice);
    for colour in &info.inventory.colours {
        info.settings.roles.set(colour.colour, colour.suggested);
    }
    project.set_settings(info.settings);
    assert_eq!(project.inventory().unwrap().verdict, Verdict::Ready);
}

#[test]
fn a_gap_is_refused_at_load() {
    let mut project = AcrylicProject::new().unwrap();
    let error = project.load_svg(&fixture("gap-3px")).unwrap_err();
    assert!(error.to_string().contains("gap"), "{error}");
}

#[test]
fn what_is_not_an_svg_is_an_error() {
    let mut project = AcrylicProject::new().unwrap();
    assert!(project.load_svg(b"\x89PNG\r\n").is_err());
}

#[test]
fn nothing_runs_before_an_svg() {
    let mut project = AcrylicProject::new().unwrap();
    assert!(project.report().is_err());
    assert!(project.detected_labels().is_err());
    assert!(project.export_3mf(Slicer::Prusa, "x").is_err());
}

#[test]
fn the_report_gives_sizes_parts_and_the_colour_warning() {
    let mut project = loaded("navy-on-cream");
    let report = project.report().unwrap();
    assert!((report.width_mm.max(report.height_mm) - 100.0).abs() < 1e-9);
    assert_eq!(report.parts.len(), 2);
    assert!(report.colour_warning);

    let report = loaded("black-and-white").report().unwrap();
    assert!(!report.colour_warning);
}

#[test]
fn roles_from_the_settings_change_the_model() {
    let mut project = AcrylicProject::new().unwrap();
    let mut info = project.load_svg(&fixture("navy-on-cream")).unwrap();
    let before = project.export_3mf(Slicer::Prusa, "art").unwrap();
    // Swap the roles: the lines become base and the base lines.
    for colour in &info.inventory.colours {
        let role = match colour.chosen {
            Role::Lines => Role::Base,
            Role::Base => Role::Lines,
        };
        info.settings.roles.set(colour.colour, role);
    }
    project.set_settings(info.settings);
    let after = project.export_3mf(Slicer::Prusa, "art").unwrap();
    assert_ne!(before, after);
}

#[test]
fn mesh_buffers_match_their_parts() {
    let mut project = loaded("navy-on-cream");
    let parts = project.mesh_parts().unwrap();
    assert_eq!(parts.len(), 2);
    for i in 0..parts.len() {
        let positions = project.mesh_positions(i).unwrap();
        let indices = project.mesh_indices(i).unwrap();
        assert_eq!(positions.len() % 3, 0);
        assert_eq!(indices.len() % 3, 0);
        let vertices = (positions.len() / 3) as u32;
        assert!(indices.iter().all(|&v| v < vertices));
    }
    assert!(project.mesh_positions(parts.len()).is_err());
}

#[test]
fn the_vector_model_is_there_for_step() {
    let mut project = loaded("navy-on-cream");
    assert!(project.vector_model().is_ok());
    assert!(loaded("four-colours").vector_model().is_ok());
}

/// The browser's STEP comes from this model through `step-studio-wasm-step`,
/// so the same model means the CLI's STEP.
#[test]
fn the_vector_model_is_the_clis() {
    for name in ["navy-on-cream", "four-colours", "island-in-ring"] {
        let mut project = AcrylicProject::new().unwrap();
        let info = project.load_svg(&fixture(name)).unwrap();
        let (x, _) = info
            .settings
            .scale
            .size(info.bounds.width, info.bounds.height);
        let mut cli = AcrylicJob {
            size_x: x.0,
            ..AcrylicJob::svg(fixture(name))
        }
        .pipeline()
        .unwrap();
        assert!(
            project.vector_model().unwrap() == cli.vector_model().unwrap(),
            "{name}"
        );
    }
}
