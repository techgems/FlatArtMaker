//! Runs an SVG through the acrylic applet's stages and writes its downloads.
//!
//! `cargo run -p step-studio-cli --example acrylic_export -- <svg> <out dir>
//!  [size x mm] [base mm] [lines mm] [reference .step]`
//!
//! Prints the colours, the gap check, the mesh parts and the STEP read back,
//! and the reference STEP's summary when given one.

use std::path::Path;
use step_studio_3mf::{BambuDialect, PrusaDialect, ThreeMfExporter};
use step_studio_cli::Job;
use step_studio_domain::settings::LayerHeight;
use step_studio_domain::{
    AcrylicSettings, BaseHeight, BrightnessCutoff, ColourRoles, ExportOptions, Mm,
};
use step_studio_gaps::ClosingGapFinder;
use step_studio_mesh::Extruder;
use step_studio_pipelines::acrylic::colours::{inventory, recolour};
use step_studio_pipelines::acrylic::gaps::{find, refuse};
use step_studio_pipelines::acrylic::model::{mesh_settings, vector_model};
use step_studio_ports::testkit::mesh::signed_volume;
use step_studio_ports::{Exporter, MeshBuilder};
use step_studio_step_truck::{StepExporter, check};
use step_studio_tri_itriangle::ITriangulator;
use step_studio_vector::InHouseVectorStages;

fn arg(args: &[String], i: usize) -> Option<f64> {
    args.get(i)
        .filter(|a| !a.is_empty())
        .map(|a| a.parse().expect("a number"))
}

fn summary(label: &str, step: &str) {
    match check::check(step) {
        Ok(s) => {
            let mut counts: Vec<(String, usize)> = Vec::new();
            for body in &s.bodies {
                let stem = body.split('-').next().unwrap_or(body).to_owned();
                match counts.iter_mut().find(|(n, _)| *n == stem) {
                    Some((_, c)) => *c += 1,
                    None => counts.push((stem, 1)),
                }
            }
            println!("{label}: products {:?}", s.products);
            println!("{label}: bodies {counts:?}");
            let (lo, hi) = s.bounds;
            println!(
                "{label}: x {:.2}..{:.2}  y {:.2}..{:.2}  z {:.2}..{:.2}  ({:.2} × {:.2} mm)",
                lo[0],
                hi[0],
                lo[1],
                hi[1],
                lo[2],
                hi[2],
                hi[0] - lo[0],
                hi[1] - lo[1]
            );
        }
        Err(e) => println!("{label}: does not read back: {e}"),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let svg_path = Path::new(&args[1]);
    let out = Path::new(&args[2]);
    let name = svg_path.file_stem().unwrap().to_string_lossy().into_owned();

    let mut job = Job::svg(std::fs::read(svg_path).expect("the SVG"));
    if let Some(x) = arg(&args, 3) {
        job.size_x = x;
    }
    let mut pipeline = job.pipeline().expect("read the SVG");

    let detection = pipeline.detection().unwrap().clone();
    let gaps = find(&ClosingGapFinder, &detection.labels).unwrap();
    match refuse(&gaps, &detection.labels) {
        Ok(()) => println!("gaps: none"),
        Err(e) => println!("gaps: REFUSED: {e}"),
    }

    let inventory = inventory(
        &detection.palette,
        &ColourRoles::default(),
        BrightnessCutoff::DEFAULT,
    )
    .expect("colours");
    println!("colours: {:?}", inventory.verdict);
    for c in &inventory.colours {
        println!("  {:?} -> {:?}", c.display, c.chosen);
    }

    let art = pipeline.vector_art().unwrap().clone();
    let borders = recolour(&InHouseVectorStages, &art, &inventory).expect("recolour");
    let mut settings = AcrylicSettings::with_defaults(pipeline.settings().unwrap().scale);
    if let Some(b) = arg(&args, 4) {
        settings.base_height = BaseHeight::new(Mm(b)).expect("base height");
    }
    if let Some(c) = arg(&args, 5) {
        settings.line_height = LayerHeight::new(Mm(c)).expect("line height");
    }
    let model = vector_model(borders, &settings);
    let mesh = Extruder
        .build(&model, &mesh_settings(&settings), &ITriangulator)
        .expect("mesh");
    for part in &mesh.parts {
        let z = part.mesh.vertices.iter().map(|v| v.z.0);
        let (lo, hi) = (
            z.clone().fold(f64::INFINITY, f64::min),
            z.fold(f64::NEG_INFINITY, f64::max),
        );
        println!(
            "part {:<6} slot {}  z {lo:.2}..{hi:.2}  {} triangles  {:.1} mm³ ({:.1} mm² footprint)",
            mesh.part_name(part).unwrap(),
            mesh.slot(part).unwrap().get(),
            part.mesh.triangles.len(),
            signed_volume(&part.mesh),
            signed_volume(&part.mesh) / (hi - lo)
        );
    }

    let options = ExportOptions {
        name: name.clone(),
        thumbnail: None,
    };
    std::fs::create_dir_all(out).unwrap();
    let files = [
        (
            "prusa.3mf",
            ThreeMfExporter::new(Box::new(PrusaDialect))
                .export(&mesh, &options)
                .unwrap(),
        ),
        (
            "bambu.3mf",
            ThreeMfExporter::new(Box::new(BambuDialect))
                .export(&mesh, &options)
                .unwrap(),
        ),
        ("step", StepExporter.export(&model, &options).unwrap()),
    ];
    for (extension, bytes) in &files {
        let path = out.join(format!("{name}.acrylic.{extension}"));
        std::fs::write(&path, bytes).unwrap();
        println!("wrote {} ({} bytes)", path.display(), bytes.len());
    }
    summary("ours", std::str::from_utf8(&files[2].1).unwrap());
    if let Some(reference) = args.get(6) {
        let text = std::fs::read_to_string(reference).expect("the reference STEP");
        summary("reference", &text);
    }
}
