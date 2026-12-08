//! `stepstudio`: turns a finished colour SVG into a colour-separated 3MF (and,
//! optionally, an SVG and a STEP file).

use clap::{Parser, ValueEnum};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use step_studio_cli::{Job, Slicer};
use step_studio_domain::{EditLog, ExportOptions};
use step_studio_pipelines::THUMBNAIL_SIDE;

#[derive(Debug, Clone, Copy, ValueEnum)]
enum SlicerArg {
    /// PrusaSlicer.
    Prusa,
    /// Bambu Studio and Orca-based slicers.
    Bambu,
}

/// Turns a finished colour SVG into a colour-separated 3MF.
#[derive(Debug, Parser)]
#[command(name = "stepstudio", version)]
struct Args {
    /// The input SVG.
    input: PathBuf,
    /// The 3MF to write.
    output: PathBuf,
    /// Which slicer the 3MF is for.
    #[arg(long, value_enum)]
    slicer: SlicerArg,
    /// Also write the art as an SVG here.
    #[arg(long)]
    svg: Option<PathBuf>,
    /// Also write the model as a STEP file here, for CAD.
    #[arg(long)]
    step: Option<PathBuf>,
    /// How many output colours (filaments) to merge the SVG's colours down
    /// to, from 1 up to the number of colours it has. Default: every colour.
    #[arg(long = "output-colors")]
    output_colours: Option<u16>,
    /// Base height B in mm. 0 means no base.
    #[arg(long, default_value_t = 3.4)]
    base: f64,
    /// Colour layer height C in mm.
    #[arg(long, default_value_t = 1.0)]
    layer: f64,
    /// The art's width in mm. The height follows the aspect ratio.
    #[arg(long = "size-x", default_value_t = 100.0)]
    size_x: f64,
    /// A saved edit log (JSON) to replay.
    #[arg(long)]
    edits: Option<PathBuf>,
    /// Don't print where the files were written. Warnings and errors still print.
    #[arg(short, long)]
    quiet: bool,
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|e| format!("can't read {}: {e}", path.display()))
}

fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    std::fs::write(path, bytes).map_err(|e| format!("can't write {}: {e}", path.display()))
}

/// Tells the user where each written file is, as a full path.
fn report_written(paths: &[&Path]) {
    println!("Files generated successfully:");
    for path in paths {
        // `absolute` doesn't touch the file system, so it can't fail on a file we just wrote
        // unless the working directory is gone; fall back to the path as given.
        let shown = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
        println!("  {}", shown.display());
    }
}

/// Only SVG input is accepted; an image has to be vectorised first.
fn require_svg(path: &Path) -> Result<(), String> {
    let is_svg = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("svg"));
    if is_svg {
        return Ok(());
    }
    Err(format!(
        "{} is not an SVG. Only SVG files are accepted: vectorise an image first, \
         for example with Affinity's Image Trace or Inkscape's Trace Bitmap",
        path.display()
    ))
}

fn run(args: Args) -> Result<(), String> {
    require_svg(&args.input)?;
    let edits = match &args.edits {
        Some(path) => serde_json::from_slice::<EditLog>(&read(path)?)
            .map_err(|e| format!("can't read the edit log {}: {e}", path.display()))?,
        None => EditLog::new(),
    };
    let job = Job {
        output_colours: args.output_colours,
        base: args.base,
        layer: args.layer,
        size_x: args.size_x,
        edits,
        ..Job::svg(read(&args.input)?)
    };
    let slicer = match args.slicer {
        SlicerArg::Prusa => Slicer::Prusa,
        SlicerArg::Bambu => Slicer::Bambu,
    };
    let fail = |e: step_studio_domain::Error| e.to_string();
    let mut pipeline = job.pipeline().map_err(fail)?;
    let name = args
        .input
        .file_stem()
        .map_or("FlatArt".into(), |s| s.to_string_lossy().into_owned());
    let options = ExportOptions {
        name,
        thumbnail: Some(pipeline.thumbnail(THUMBNAIL_SIDE).map_err(fail)?),
    };
    write(
        &args.output,
        &pipeline.export(slicer.exporter(), &options).map_err(fail)?,
    )?;
    let mut written = vec![args.output.as_path()];
    if let Some(svg) = &args.svg {
        write(svg, &pipeline.export("svg", &options).map_err(fail)?)?;
        written.push(svg);
    }
    if let Some(step) = &args.step {
        write(step, &pipeline.export("step", &options).map_err(fail)?)?;
        written.push(step);
    }
    for dropped in &pipeline.mapped().map_err(fail)?.dropped_edits {
        eprintln!("warning: an edit was dropped: {dropped:?}");
    }
    if !args.quiet {
        report_written(&written);
    }
    Ok(())
}

fn main() -> ExitCode {
    match run(Args::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("stepstudio: {message}");
            ExitCode::FAILURE
        }
    }
}
