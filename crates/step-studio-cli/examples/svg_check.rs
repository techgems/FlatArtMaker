//! Checks each SVG stage on a file: `cargo run --example svg_check -- path.svg`.

use std::time::Instant;
use step_studio_cli::Job;
use step_studio_domain::settings::FlattenSettings;

fn main() {
    let path = std::env::args().nth(1).expect("an SVG path");
    let job = Job::svg(std::fs::read(&path).expect("readable"));
    let t = Instant::now();
    let mut pipeline = job.pipeline().expect("pipeline");
    println!("pipeline {:?}", t.elapsed());
    let t = Instant::now();
    let art = pipeline.vector_art().expect("vector art").clone();
    println!(
        "flatten {:?}: {} fills, {} faces, {} borders, {} junctions",
        t.elapsed(),
        art.fills.len(),
        art.borders.faces.len(),
        art.borders.borders.len(),
        art.borders.junctions.len()
    );
    if std::env::args().any(|a| a == "--check") {
        step_studio_ports::testkit::shape_flattener::check(&art, &FlattenSettings::SVG, "flatten");
        println!("flatten: structure ok");
    }
    let t = Instant::now();
    match pipeline.border_map() {
        Ok(map) => println!(
            "recolour {:?}: {} faces, {} borders",
            t.elapsed(),
            map.faces.len(),
            map.borders.len()
        ),
        Err(e) => println!("recolour failed: {e}"),
    }
}
