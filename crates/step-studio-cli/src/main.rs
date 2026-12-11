//! `stepstudio`: turns a finished colour SVG into a colour-separated 3MF (and,
//! optionally, an SVG and a STEP file). `stepstudio acrylic` turns line art
//! into a white base with raised black lines, to paint by hand.

use clap::{Args, Parser, Subcommand, ValueEnum};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use step_studio_cli::{AcrylicJob, Job, Slicer, hex, parse_hex};
use step_studio_domain::{ColourInventory, EditLog, ExportOptions, Role, Verdict};
use step_studio_pipelines::THUMBNAIL_SIDE;

#[derive(Debug, Clone, Copy, ValueEnum)]
enum SlicerArg {
    /// PrusaSlicer.
    Prusa,
    /// Bambu Studio and Orca-based slicers.
    Bambu,
}

impl SlicerArg {
    fn slicer(self) -> Slicer {
        match self {
            SlicerArg::Prusa => Slicer::Prusa,
            SlicerArg::Bambu => Slicer::Bambu,
        }
    }
}

/// Turns a finished colour SVG into a colour-separated 3MF.
#[derive(Debug, Parser)]
#[command(
    name = "stepstudio",
    version,
    args_conflicts_with_subcommands = true,
    subcommand_negates_reqs = true
)]
struct Cli {
    #[command(subcommand)]
    applet: Option<Applet>,
    #[command(flatten)]
    flat_art: FlatArtArgs,
}

#[derive(Debug, Subcommand)]
enum Applet {
    /// Line art to paint by hand: a white base with the lines raised in
    /// black. Writes a 3MF (with --slicer) or a STEP file, by the output's
    /// extension.
    Acrylic(AcrylicArgs),
}

#[derive(Debug, Args)]
struct FlatArtArgs {
    /// The input SVG.
    #[arg(required = true)]
    input: Option<PathBuf>,
    /// The 3MF to write.
    #[arg(required = true)]
    output: Option<PathBuf>,
    /// Which slicer the 3MF is for.
    #[arg(long, value_enum, required = true)]
    slicer: Option<SlicerArg>,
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

#[derive(Debug, Args)]
struct AcrylicArgs {
    /// The input SVG.
    input: PathBuf,
    /// The file to write: a `.3mf` (needs --slicer) or a `.step`.
    output: PathBuf,
    /// Which slicer the 3MF is for.
    #[arg(long, value_enum)]
    slicer: Option<SlicerArg>,
    /// Base height B in mm, at least 1.
    #[arg(long = "base-height", default_value_t = 3.4)]
    base_height: f64,
    /// The lines' height C above the base, in mm.
    #[arg(long = "line-height", default_value_t = 1.0)]
    line_height: f64,
    /// The art's width in mm. The height follows the aspect ratio.
    #[arg(long = "size-x", default_value_t = 100.0)]
    size_x: f64,
    /// Leave the base open under areas inside the lines that count as
    /// outside. By default they're filled.
    #[arg(long = "no-fill-holes")]
    no_fill_holes: bool,
    /// A colour of the SVG to print as raised lines, as #rrggbb. Repeatable.
    #[arg(long = "lines", value_parser = parse_hex)]
    lines: Vec<step_studio_domain::Rgb>,
    /// A colour of the SVG to print as base, as #rrggbb. Repeatable.
    #[arg(long = "base", value_parser = parse_hex)]
    base: Vec<step_studio_domain::Rgb>,
    /// Don't print where the file was written. Warnings and errors still print.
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

fn is_svg(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("svg"))
}

/// Only SVG input is accepted; an image has to be vectorised first.
fn require_svg(path: &Path) -> Result<(), String> {
    if is_svg(path) {
        return Ok(());
    }
    Err(format!(
        "{} is not an SVG. Only SVG files are accepted: vectorise an image first, \
         for example with Affinity's Image Trace or Inkscape's Trace Bitmap",
        path.display()
    ))
}

/// The root part's name: the input's file name, without its extension.
fn name_of(path: &Path, fallback: &str) -> String {
    path.file_stem()
        .map_or(fallback.into(), |s| s.to_string_lossy().into_owned())
}

fn fail(e: step_studio_domain::Error) -> String {
    e.to_string()
}

fn run_flat_art(args: FlatArtArgs) -> Result<(), String> {
    let (Some(input), Some(output), Some(slicer)) = (args.input, args.output, args.slicer) else {
        return Err("give the input SVG, the 3MF to write and --slicer".into());
    };
    require_svg(&input)?;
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
        ..Job::svg(read(&input)?)
    };
    let mut pipeline = job.pipeline().map_err(fail)?;
    let options = ExportOptions {
        name: name_of(&input, "FlatArt"),
        thumbnail: Some(pipeline.thumbnail(THUMBNAIL_SIDE).map_err(fail)?),
    };
    write(
        &output,
        &pipeline
            .export(slicer.slicer().exporter(), &options)
            .map_err(fail)?,
    )?;
    let mut written = vec![output.as_path()];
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

/// The colour warning (`specs/acrylic-flat-to-paint.md`, "Inputs"), with
/// each colour's role, when the art isn't exactly black and white.
fn warn_colours(inventory: &ColourInventory) {
    if inventory.black_and_white {
        return;
    }
    eprintln!(
        "warning: the art holds colours other than black and white; the output \
         is only black lines on a white base. Each colour's role:"
    );
    let mut colours: Vec<_> = inventory.colours.iter().collect();
    colours.sort_by(|a, b| b.share.total_cmp(&a.share));
    for c in colours {
        let role = match c.chosen {
            Role::Lines => "lines",
            Role::Base => "base",
        };
        let why = if c.chosen == c.suggested {
            "suggested"
        } else {
            "set"
        };
        eprintln!(
            "  {}  {role:<5} ({why})  {:5.1}% of the art",
            hex(c.display),
            c.share * 100.0
        );
    }
    if inventory.verdict == Verdict::NeedsChoice {
        eprintln!("  The suggestions were used. Set roles with --lines and --base.");
    }
}

fn run_acrylic(args: AcrylicArgs) -> Result<(), String> {
    if !is_svg(&args.input) {
        return Err(format!(
            "{} is not an SVG. The acrylic command takes SVG files only for now: \
             trace an image into an SVG first, for example with Inkscape's Trace Bitmap",
            args.input.display()
        ));
    }
    let extension = args
        .output
        .extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase());
    let exporter = match (extension.as_deref(), args.slicer) {
        (Some("3mf"), Some(slicer)) => slicer.slicer().exporter(),
        (Some("3mf"), None) => return Err("a 3MF needs --slicer prusa or bambu".into()),
        (Some("step" | "stp"), _) => "step",
        _ => {
            return Err(format!(
                "{} must end in .3mf or .step",
                args.output.display()
            ));
        }
    };
    let roles = (args.lines.iter().map(|&c| (c, Role::Lines)))
        .chain(args.base.iter().map(|&c| (c, Role::Base)))
        .collect();
    let job = AcrylicJob {
        base: args.base_height,
        lines: args.line_height,
        size_x: args.size_x,
        fill_base_holes: !args.no_fill_holes,
        roles,
        ..AcrylicJob::svg(read(&args.input)?)
    };
    let mut pipeline = job.pipeline().map_err(fail)?;
    pipeline.check_gaps().map_err(fail)?;
    let inventory = pipeline.inventory().map_err(fail)?;
    warn_colours(inventory);
    if inventory.mapping().is_err() {
        let colours: Vec<String> = inventory.colours.iter().map(|c| hex(c.display)).collect();
        return Err(format!(
            "no colour is set as lines, so nothing would be raised to hold the paint \
             back. Set one with --lines; the art's colours are {}",
            colours.join(", ")
        ));
    }
    let thumbnail = match exporter {
        "step" => None,
        _ => Some(pipeline.thumbnail(THUMBNAIL_SIDE).map_err(fail)?),
    };
    let options = ExportOptions {
        name: name_of(&args.input, "Acrylic"),
        thumbnail,
    };
    write(
        &args.output,
        &pipeline.export(exporter, &options).map_err(fail)?,
    )?;
    if !args.quiet {
        report_written(&[args.output.as_path()]);
    }
    Ok(())
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.applet {
        Some(Applet::Acrylic(args)) => run_acrylic(args),
        None => run_flat_art(cli.flat_art),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("stepstudio: {message}");
            ExitCode::FAILURE
        }
    }
}
