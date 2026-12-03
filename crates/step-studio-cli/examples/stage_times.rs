//! Times each stage on an SVG, with the defaults:
//! `cargo run --release -p step-studio-cli --example stage_times -- in.svg`
use std::time::Instant;
use step_studio_cli::Job;

fn main() {
    let path = std::env::args().nth(1).expect("an SVG path");
    let svg = std::fs::read(path).unwrap();
    let t = Instant::now();
    let mut p = Job::svg(svg).pipeline().unwrap();
    eprintln!("read, flatten and detect {:?}", t.elapsed());
    let n = p.detection().unwrap().palette.colours().len();
    eprintln!("({n} colours)");
    let t = Instant::now();
    p.mapped().unwrap();
    eprintln!("map {:?}", t.elapsed());
    let t = Instant::now();
    p.painted().unwrap();
    eprintln!("paint {:?}", t.elapsed());
    let t = Instant::now();
    let b = p.border_map().unwrap();
    eprintln!(
        "recolour {:?} ({} borders, {} faces)",
        t.elapsed(),
        b.borders.len(),
        b.faces.len()
    );
    let t = Instant::now();
    let m = p.mesh().unwrap();
    let tris: usize = m.parts.iter().map(|x| x.mesh.triangles.len()).sum();
    eprintln!(
        "mesh {:?} ({} parts, {tris} triangles)",
        t.elapsed(),
        m.parts.len()
    );
}
