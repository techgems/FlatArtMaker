//! The acrylic applet's gap check (`specs/acrylic-flat-to-paint.md`,
//! "From an SVG" → "Gaps"), on the hand-made SVGs in `fixtures/acrylic/`,
//! read and detected by flat art's own adapters. The ring fixtures are a
//! square ring 40 px thick split by a bar, drawn in a 1024-unit view box so
//! a unit is an image-space pixel; their gaps are in the top line, left of
//! the bar.

use step_studio_cli::Job;
use step_studio_domain::{Error, Gap};
use step_studio_gaps::ClosingGapFinder;
use step_studio_pipelines::acrylic::gaps::{find, refuse};

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/acrylic");

/// The gaps found in a fixture, and the stage's verdict on them.
fn check(name: &str) -> (Vec<Gap>, Result<(), Error>) {
    let path = format!("{FIXTURES}/{name}.svg");
    let mut pipeline = Job::svg(std::fs::read(&path).expect(&path))
        .pipeline()
        .expect(name);
    let labels = &pipeline.detection().unwrap().labels;
    let gaps = find(&ClosingGapFinder, labels).unwrap();
    let verdict = refuse(&gaps, labels);
    (gaps, verdict)
}

fn message(name: &str) -> String {
    match check(name).1 {
        Err(Error::InvalidInput(message)) => message,
        other => panic!("{name}: expected a refusal, got {other:?}"),
    }
}

#[test]
fn a_closed_ring_has_no_gap() {
    let (gaps, verdict) = check("closed-ring");
    assert!(gaps.is_empty(), "{gaps:?}");
    assert!(verdict.is_ok());
}

#[test]
fn gaps_up_to_5_px_are_refused_naming_where() {
    for name in ["gap-1px", "gap-3px"] {
        let (gaps, _) = check(name);
        assert_eq!(gaps.len(), 1, "{name}: {gaps:?}");
        let at = gaps[0].at;
        assert!((230.0..=255.0).contains(&at.x.0), "{name}: {at:?}");
        assert!(at.y.0 <= 6.0, "{name}: {at:?}");
        // The left compartment, 452 × 944 px, and the opening through the
        // 40 px line, less what lies within 5 px of the outside.
        assert!(
            (400_000.0..=426_688.0 + 40.0 * 3.0).contains(&gaps[0].behind),
            "{name}: {}",
            gaps[0].behind
        );
        let message = message(name);
        assert!(message.contains("a gap (near"), "{name}: {message}");
        assert!(
            message.contains("near the top left, 2"),
            "{name}: {message}"
        );
        assert!(message.contains("no base"), "{name}: {message}");
    }
}

#[test]
fn a_gap_well_under_a_pixel_is_refused() {
    // 0.05 units of 100: the measured gap that loses the compartment's base.
    let (gaps, verdict) = check("gap-tiny");
    assert_eq!(gaps.len(), 1, "{gaps:?}");
    assert!(verdict.is_err());
}

#[test]
fn shallow_notches_are_intended() {
    let (gaps, verdict) = check("notches");
    assert!(gaps.is_empty(), "{gaps:?}");
    assert!(verdict.is_ok());
}

#[test]
fn wide_breaks_are_refused() {
    // An 8 px opening into a compartment.
    let (gaps, _) = check("gap-8px");
    assert_eq!(gaps.len(), 1, "{gaps:?}");
    assert!((200.0..=290.0).contains(&gaps[0].at.x.0), "{gaps:?}");
    assert!(message("gap-8px").contains("near the top left"));

    // A lid whose ring is left unfinished over about 110 px at the top left,
    // round a closed inner line: the band between them would get no base.
    let (gaps, _) = check("unfinished-lid");
    assert_eq!(gaps.len(), 1, "{gaps:?}");
    let at = gaps[0].at;
    assert!(at.x.0 < 341.0 && at.y.0 < 341.0, "top left: {at:?}");
    assert!(gaps[0].behind > 100_000.0, "the band: {}", gaps[0].behind);
    assert!(message("unfinished-lid").contains("near the top left"));
}

#[test]
fn a_closed_lid_is_accepted() {
    let (gaps, verdict) = check("closed-lid");
    assert!(gaps.is_empty(), "{gaps:?}");
    assert!(verdict.is_ok());
}

#[test]
fn a_bay_with_a_3_px_mouth_is_refused() {
    let (gaps, _) = check("bay-3px");
    assert_eq!(gaps.len(), 1, "{gaps:?}");
    assert!((490.0..=512.0).contains(&gaps[0].at.x.0), "{gaps:?}");
    // The 200 px bay, less its covered band.
    assert!((30_000.0..=40_300.0).contains(&gaps[0].behind), "{gaps:?}");
    assert!(message("bay-3px").contains("near the top,"));
}

#[test]
fn only_the_gapped_enclosure_is_named() {
    // gap-3px's right compartment is closed.
    let message = message("gap-3px");
    assert!(!message.contains(" gaps "), "{message}");
    assert!(!message.contains("right"), "{message}");
}

#[test]
fn a_base_shape_under_a_gapped_line_seals_it() {
    let (gaps, verdict) = check("base-under-gap");
    assert!(gaps.is_empty(), "{gaps:?}");
    assert!(verdict.is_ok());
}

#[test]
fn specks_under_the_floor_are_ignored() {
    let (gaps, verdict) = check("speck");
    assert!(gaps.is_empty(), "{gaps:?}");
    assert!(verdict.is_ok());
}

#[test]
fn task_33s_closed_fixtures_are_accepted() {
    for name in [
        "black-and-white",
        "navy-on-cream",
        "grey-on-white",
        "equal-lightness",
        "one-colour",
        "one-light-colour",
        "four-colours",
        "near-identical",
        "hidden",
    ] {
        let (gaps, verdict) = check(name);
        assert!(gaps.is_empty(), "{name}: {gaps:?}");
        assert!(verdict.is_ok(), "{name}");
    }
}

#[test]
fn the_same_input_gives_the_same_gaps() {
    for name in ["gap-3px", "bay-3px", "closed-ring", "unfinished-lid"] {
        assert_eq!(check(name), check(name), "{name}");
    }
}
