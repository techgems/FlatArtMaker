//! The `stepstudio` binary takes SVG only.

use std::process::Command;

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures");

#[test]
fn an_image_is_refused_with_a_clear_message() {
    let out = std::env::temp_dir().join("step-studio-cli-refuses-an-image.3mf");
    let run = Command::new(env!("CARGO_BIN_EXE_stepstudio"))
        .args(["art.png", out.to_str().unwrap(), "--slicer", "prusa"])
        .output()
        .unwrap();
    assert!(!run.status.success());
    let message = String::from_utf8_lossy(&run.stderr);
    assert!(
        message.contains("Only SVG files are accepted"),
        "got: {message}"
    );
    assert!(!out.exists(), "nothing is written");
}

#[test]
fn an_svg_is_turned_into_a_3mf() {
    let out = std::env::temp_dir().join("step-studio-cli-turns-an-svg.3mf");
    let svg = format!("{FIXTURES}/charmander/charmander.svg");
    let run = Command::new(env!("CARGO_BIN_EXE_stepstudio"))
        .args([&svg, out.to_str().unwrap(), "--slicer", "bambu", "-q"])
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    assert!(std::fs::metadata(&out).unwrap().len() > 0);
    std::fs::remove_file(out).unwrap();
}
