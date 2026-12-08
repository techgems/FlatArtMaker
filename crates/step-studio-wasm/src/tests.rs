use crate::project::Project;
use crate::types::Slicer;
use step_studio_cli::Job;
use step_studio_domain::ExportOptions;
use step_studio_domain::settings::OutputColourTarget;
use step_studio_pipelines::THUMBNAIL_SIDE;

fn dragonite() -> Vec<u8> {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/dragonite/dragonite-colored.svg"
    );
    std::fs::read(path).unwrap()
}

/// A 30 × 20 SVG: a red and a blue 10 × 10 square on the top-left, the rest
/// clear.
const TINY: &[u8] =
    br##"<svg xmlns="http://www.w3.org/2000/svg" width="30" height="20" viewBox="0 0 30 20">
  <rect x="0" y="0" width="10" height="10" fill="#ff0000"/>
  <rect x="10" y="0" width="10" height="10" fill="#0000ff"/>
</svg>"##;

fn tiny() -> Project {
    let mut project = Project::new().unwrap();
    project.load_svg(TINY).unwrap();
    project
}

#[test]
fn an_svg_gives_the_clis_3mf_with_one_colour_per_fill() {
    let svg = dragonite();
    let mut project = Project::new().unwrap();
    let info = project.load_svg(&svg).unwrap();
    assert_eq!(info.settings.advanced.output_colours, None);
    assert_eq!(project.mapped().unwrap().palette.colours().len(), 13);
    let longest = info.bounds.width.max(info.bounds.height);
    let (x, y) = info
        .settings
        .scale
        .size(info.bounds.width, info.bounds.height);
    assert!(
        (x.0.max(y.0) - 100.0).abs() < 1e-9,
        "{longest}: {x:?} × {y:?}"
    );

    // The CLI sizes by width; give it the same scale.
    let mut cli = Job {
        size_x: x.0,
        ..Job::svg(svg)
    }
    .pipeline()
    .unwrap();
    let options = ExportOptions {
        name: "dragonite".into(),
        thumbnail: Some(cli.thumbnail(THUMBNAIL_SIDE).unwrap()),
    };
    for (slicer, id) in [(Slicer::Prusa, "3mf-prusa"), (Slicer::Bambu, "3mf-bambu")] {
        let expected = cli.export(id, &options).unwrap();
        let got = project.export_3mf(slicer, "dragonite").unwrap();
        assert!(
            got == expected,
            "{id}: {} vs {} bytes",
            got.len(),
            expected.len()
        );
    }
}

#[test]
fn a_colour_count_merges_the_closest_colours() {
    let mut project = Project::new().unwrap();
    let mut settings = project.load_svg(&dragonite()).unwrap().settings;
    settings.advanced.output_colours = Some(OutputColourTarget::new(5).unwrap());
    project.set_settings(settings.clone());
    assert_eq!(project.mapped().unwrap().palette.colours().len(), 5);

    settings.advanced.output_colours = None;
    project.set_settings(settings);
    assert_eq!(project.mapped().unwrap().palette.colours().len(), 13);
}

#[test]
fn loading_gives_bounds_and_defaults_sized_to_100_mm() {
    let mut project = Project::new().unwrap();
    let info = project.load_svg(TINY).unwrap();
    let (w, h) = (info.bounds.width, info.bounds.height);
    assert!(w.abs_diff(2 * h) <= 1, "the squares are 2:1, got {w} × {h}");
    let (x, y) = info.settings.scale.size(w, h);
    assert!((x.0 - 100.0).abs() < 1e-9, "{x:?}");
    assert!((y.0 - 50.0).abs() < 0.2, "{y:?}");
}

#[test]
fn what_is_not_an_svg_is_an_error() {
    let mut project = Project::new().unwrap();
    let png = [137, 80, 78, 71, 13, 10, 26, 10];
    assert!(project.load_svg(&png).is_err());
}

#[test]
fn nothing_runs_before_an_svg() {
    let mut project = Project::new().unwrap();
    assert!(project.mapped().is_err());
    assert!(project.mesh_parts().is_err());
}

#[test]
fn the_label_map_covers_the_art() {
    let mut project = tiny();
    let info = project.mapped().unwrap();
    let labels = project.output_labels().unwrap();
    assert_eq!(labels.len(), (info.width * info.height) as usize);
    let inside: Vec<u16> = labels
        .iter()
        .copied()
        .filter(|&l| l != info.outside)
        .collect();
    assert!(!inside.is_empty());
    let ids: Vec<u16> = info.palette.colours().iter().map(|c| c.id.0).collect();
    assert!(inside.iter().all(|l| ids.contains(l)), "{inside:?}");

    let detected = project.detected_labels().unwrap();
    assert_eq!(detected.len(), labels.len());
    let count = info.detected.colours().len() as u16;
    assert_eq!(count, 2);
    assert!(
        detected.iter().all(|&l| l == info.outside || l < count),
        "{detected:?}"
    );
}

#[test]
fn the_output_labels_show_painted_areas() {
    use step_studio_domain::{EditLog, EditOp, Paint, PxPoint};
    let mut project = tiny();
    let info = project.mapped().unwrap();
    let before = project.output_labels().unwrap();
    let cell = 5 * info.width as usize + 5;
    let other = info
        .palette
        .colours()
        .iter()
        .map(|c| c.id)
        .find(|id| id.0 != before[cell])
        .expect("two colours");
    let mut log = EditLog::new();
    log.push(EditOp::PaintRegion(Paint {
        at: PxPoint::new(5.5, 5.5),
        colour: other,
    }));
    project.apply_edits(log);
    assert_eq!(project.output_labels().unwrap()[cell], other.0);
    assert!(project.dropped_edits().unwrap().is_empty());

    // An edit naming a colour that doesn't exist is reported, not applied.
    let mut bad = EditLog::new();
    bad.push(EditOp::PaintRegion(Paint {
        at: PxPoint::new(5.5, 5.5),
        colour: step_studio_domain::OutputColourId(999),
    }));
    project.apply_edits(bad);
    assert_eq!(project.dropped_edits().unwrap().len(), 1);
    assert_eq!(project.report().unwrap().dropped_edits.len(), 1);
}

#[test]
fn mesh_buffers_match_their_parts() {
    let mut project = tiny();
    let parts = project.mesh_parts().unwrap();
    assert!(!parts.is_empty());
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
fn the_svg_exports() {
    let mut project = tiny();
    let svg = String::from_utf8(project.export_svg("tiny").unwrap()).unwrap();
    assert!(svg.contains("<title>tiny</title>"), "{svg}");
}
