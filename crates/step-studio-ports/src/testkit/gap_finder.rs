//! Conformance suite for [`GapFinder`].
//!
//! The cases are drawn in cells on small maps: a ring 6 cells thick, split
//! in two by a bar, with openings cut into its walls. Most cases use
//! [`GapSettings::NARROW`], closing openings up to 5 px; the depth cases
//! use a 20 px width.

use super::ok;
use crate::GapFinder;
use step_studio_domain::settings::TraceUpscale;
use step_studio_domain::{Gap, GapSettings, Label, LabelMap, Px};

const W: u32 = 120;
const H: u32 = 100;
const WALL: u32 = 6;
/// The bar splitting the ring into a left and a right compartment.
const BAR: (u32, u32) = (57, 63);

/// A map `scale` cells per source pixel, solid where `solid(x, y)` says,
/// in source pixels. Solid cells take label 0, or 1 on the bar, so the
/// suite checks that any label counts as solid.
fn map(scale: u8, solid: impl Fn(u32, u32) -> bool) -> LabelMap {
    let s = u32::from(scale);
    let (w, h) = (W * s, H * s);
    let labels = (0..h)
        .flat_map(|y| (0..w).map(move |x| (x / s, y / s)))
        .map(|(x, y)| match solid(x, y) {
            true if (BAR.0..BAR.1).contains(&x) => Label(1),
            true => Label(0),
            false => Label::OUTSIDE,
        })
        .collect();
    LabelMap::new(w, h, TraceUpscale::new(scale).unwrap(), labels).unwrap()
}

/// The split ring, with `openings` cut out: `(x, y, width, height)`.
fn ring(scale: u8, openings: &[(u32, u32, u32, u32)]) -> LabelMap {
    map(scale, |x, y| {
        let wall = !(WALL..W - WALL).contains(&x) || !(WALL..H - WALL).contains(&y);
        let bar = (BAR.0..BAR.1).contains(&x);
        let cut = openings
            .iter()
            .any(|&(ox, oy, ow, oh)| (ox..ox + ow).contains(&x) && (oy..oy + oh).contains(&y));
        (wall || bar) && !cut
    })
}

/// An opening `width` wide through the top wall at `x`.
fn top(x: u32, width: u32) -> (u32, u32, u32, u32) {
    (x, 0, width, WALL)
}

fn find(finder: &dyn GapFinder, labels: &LabelMap, case: &str) -> Vec<Gap> {
    ok(finder.find(labels, &GapSettings::NARROW), case)
}

/// Openings up to 20 px close; 200 px² behind is a gap.
const DEEP: GapSettings = GapSettings {
    width: Px(20.0),
    min_behind: Px(200.0),
};

/// `gap` is at the opening through the top wall from `x` to `x + width`.
fn assert_at_top_opening(gap: &Gap, x: u32, width: u32, case: &str) {
    let (gx, gy) = (gap.at.x.0, gap.at.y.0);
    assert!(
        gx >= f64::from(x) - 3.0 && gx <= f64::from(x + width) + 3.0,
        "{case}: gap at x = {gx}, opening runs {x}..{}",
        x + width
    );
    assert!(
        (-0.5..=f64::from(WALL)).contains(&gy),
        "{case}: gap at y = {gy}, the wall runs 0..{WALL}"
    );
}

pub fn run(finder: &dyn GapFinder) {
    closed_rings_have_no_gap(finder);
    narrow_openings_are_gaps(finder);
    wide_openings_are_not(finder);
    only_the_gapped_area_is_named(finder);
    one_area_is_one_gap(finder);
    gaps_are_ordered(finder);
    specks_are_ignored(finder);
    only_deep_areas_count(finder);
    sizes_are_in_source_pixels(finder);
    empty_and_full_maps(finder);
    deterministic(finder);
}

fn closed_rings_have_no_gap(finder: &dyn GapFinder) {
    let case = "closed ring";
    assert!(find(finder, &ring(1, &[]), case).is_empty(), "{case}");
}

fn narrow_openings_are_gaps(finder: &dyn GapFinder) {
    for width in [1, 3, 5] {
        let case = format!("a {width} px opening");
        let gaps = find(finder, &ring(1, &[top(25, width)]), &case);
        assert_eq!(gaps.len(), 1, "{case}: {gaps:?}");
        assert_at_top_opening(&gaps[0], 25, width, &case);
        // The left compartment, 51 × 88 cells inside, and the opening
        // through the wall, less what lies within 5 px of the outside.
        let behind = gaps[0].behind;
        assert!(
            (3000.0..=51.0 * 88.0 + f64::from(width * WALL)).contains(&behind),
            "{case}: {behind} px² behind"
        );
    }
}

fn wide_openings_are_not(finder: &dyn GapFinder) {
    for width in [8, 20] {
        let case = format!("an {width} px opening");
        let gaps = find(finder, &ring(1, &[top(25, width)]), &case);
        assert!(gaps.is_empty(), "{case}: {gaps:?}");
    }
    let case = "notches into the wall, not through it";
    let notches = [(20, 0, 3, 4), (90, 0, 2, 5), (0, 40, 4, 3)];
    assert!(find(finder, &ring(1, &notches), case).is_empty(), "{case}");
}

fn only_the_gapped_area_is_named(finder: &dyn GapFinder) {
    let case = "two compartments, one gapped";
    let gaps = find(finder, &ring(1, &[top(25, 3)]), case);
    assert_eq!(gaps.len(), 1, "{case}: {gaps:?}");
    assert!(gaps[0].at.x.0 < f64::from(BAR.0), "{case}: on the left");
}

fn one_area_is_one_gap(finder: &dyn GapFinder) {
    let case = "one compartment, two gaps";
    let gaps = find(finder, &ring(1, &[top(15, 2), top(40, 2)]), case);
    assert_eq!(gaps.len(), 1, "{case}: {gaps:?}");
}

fn gaps_are_ordered(finder: &dyn GapFinder) {
    let case = "both compartments gapped";
    let bottom = (90, H - WALL, 3, WALL);
    let gaps = find(finder, &ring(1, &[bottom, top(25, 3)]), case);
    assert_eq!(gaps.len(), 2, "{case}: {gaps:?}");
    assert!(gaps[0].at.y.0 < gaps[1].at.y.0, "{case}: top first");
    assert!(gaps[0].at.x.0 < f64::from(BAR.0), "{case}: left first");
}

fn specks_are_ignored(finder: &dyn GapFinder) {
    let case = "a 4 × 5 pocket behind a 1 px mouth";
    let pocket = map(1, |x, y| {
        let cavity = (16..20).contains(&x) && (1..6).contains(&y);
        let mouth = x == 18 && y == 0;
        x < 40 && y < 40 && !cavity && !mouth
    });
    let gaps = find(finder, &pocket, case);
    assert!(gaps.is_empty(), "{case}: {gaps:?}");
}

fn only_deep_areas_count(finder: &dyn GapFinder) {
    let case = "a 15 px break at width 20";
    let gaps = ok(finder.find(&ring(1, &[top(25, 15)]), &DEEP), case);
    assert_eq!(gaps.len(), 1, "{case}: {gaps:?}");
    assert_at_top_opening(&gaps[0], 25, 15, case);
    // Only what lies over 20 px from the open exterior, which starts
    // beyond the covered band, counts: less than the compartment's 51 × 88.
    let behind = gaps[0].behind;
    assert!(
        (3000.0..51.0 * 88.0).contains(&behind),
        "{case}: {behind} px² behind"
    );

    let case = "a 30 px break at width 20";
    let gaps = ok(finder.find(&ring(1, &[top(15, 30)]), &DEEP), case);
    assert!(gaps.is_empty(), "{case}: {gaps:?}");

    let case = "a bay 15 px wide and 15 px deep at width 20";
    let bay = map(1, |x, y| {
        let cavity = (30..45).contains(&x) && (0..15).contains(&y);
        x < 80 && y < 60 && !cavity
    });
    let gaps = ok(finder.find(&bay, &DEEP), case);
    assert!(gaps.is_empty(), "{case}: shallow, so intended: {gaps:?}");

    let case = "a 4 px channel into a 30 × 30 pocket at width 20";
    let pocket = map(1, |x, y| {
        let cavity = (20..50).contains(&x) && (30..60).contains(&y);
        let channel = (33..37).contains(&x) && y < 30;
        x < 80 && y < 80 && !cavity && !channel
    });
    let gaps = ok(finder.find(&pocket, &DEEP), case);
    assert_eq!(gaps.len(), 1, "{case}: {gaps:?}");
    assert!(gaps[0].at.y.0 <= 1.0, "{case}: at the channel's outer end");
}

fn sizes_are_in_source_pixels(finder: &dyn GapFinder) {
    let case = "upscale 2";
    let one = find(finder, &ring(1, &[top(25, 3)]), case);
    let two = find(finder, &ring(2, &[top(25, 3)]), case);
    assert_eq!(two.len(), 1, "{case}: {two:?}");
    assert_at_top_opening(&two[0], 25, 3, case);
    let (a, b) = (one[0].behind, two[0].behind);
    assert!((a - b).abs() < 0.1 * a, "{case}: {a} px² vs {b} px²");
    let case = "upscale 2, an 8 px opening";
    let wide = find(finder, &ring(2, &[top(25, 8)]), case);
    assert!(wide.is_empty(), "{case}: 8 px stays open: {wide:?}");
}

fn empty_and_full_maps(finder: &dyn GapFinder) {
    for (case, solid) in [("all outside", false), ("all solid", true)] {
        let gaps = find(finder, &map(1, |_, _| solid), case);
        assert!(gaps.is_empty(), "{case}: {gaps:?}");
    }
}

fn deterministic(finder: &dyn GapFinder) {
    let case = "deterministic";
    let labels = ring(1, &[top(25, 3), (90, H - WALL, 1, WALL)]);
    assert_eq!(
        find(finder, &labels, case),
        find(finder, &labels, case),
        "{case}"
    );
}
