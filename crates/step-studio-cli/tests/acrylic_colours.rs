//! The acrylic applet's colour stage (`specs/acrylic-flat-to-paint.md`,
//! "From an SVG" → "Colours"), on the hand-made SVGs in
//! `fixtures/acrylic/`, read and flattened by flat art's own adapters.

use step_studio_cli::Job;
use step_studio_domain::{
    BorderMap, BrightnessCutoff, ColourInventory, ColourRoles, Error, Rgb, Role, VectorArt, Verdict,
};
use step_studio_pipelines::acrylic::colours::{inventory, recolour};
use step_studio_ports::testkit::border_map::face_area;
use step_studio_vector::InHouseVectorStages;

const FIXTURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../fixtures/acrylic");

fn job(name: &str) -> Job {
    let path = format!("{FIXTURES}/{name}.svg");
    Job::svg(std::fs::read(&path).expect(&path))
}

/// The flattened art and its inventory with `roles`.
fn read(name: &str, roles: &ColourRoles) -> (VectorArt, Result<ColourInventory, Error>) {
    let mut pipeline = job(name).pipeline().expect(name);
    let art = pipeline.vector_art().unwrap().clone();
    let palette = pipeline.detection().unwrap().palette.clone();
    (art, inventory(&palette, roles, BrightnessCutoff::DEFAULT))
}

fn hex(rgb: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", rgb.r, rgb.g, rgb.b)
}

/// Each detected colour as `(hex, suggested, chosen)`, sorted by hex.
fn colours(inventory: &ColourInventory) -> Vec<(String, Role, Role)> {
    let mut out: Vec<_> = inventory
        .colours
        .iter()
        .map(|c| (hex(c.display), c.suggested, c.chosen))
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

fn total_area(map: &BorderMap) -> f64 {
    map.faces.iter().map(|f| face_area(map, f)).sum()
}

/// Every face is lines or base, and the faces still cover the visible
/// area exactly once.
fn assert_two_roles(art: &VectorArt, map: &BorderMap, case: &str) {
    let roles = [Role::Base.output_colour(), Role::Lines.output_colour()];
    for face in &map.faces {
        assert!(roles.contains(&face.colour), "{case}: face {face:?}");
    }
    let (before, after) = (total_area(&art.borders), total_area(map));
    assert!(
        (before - after).abs() < 1e-6 * before,
        "{case}: area {before} became {after}"
    );
}

#[test]
fn exactly_black_and_white_is_ready_with_no_warning() {
    let (art, inv) = read("black-and-white", &ColourRoles::default());
    let inv = inv.unwrap();
    assert_eq!(inv.verdict, Verdict::Ready);
    assert!(inv.black_and_white);
    assert_eq!(
        colours(&inv),
        [
            ("#000000".into(), Role::Lines, Role::Lines),
            ("#ffffff".into(), Role::Base, Role::Base),
        ]
    );
    let map = recolour(&InHouseVectorStages, &art, &inv).unwrap();
    assert_two_roles(&art, &map, "black-and-white");
    let lines = Role::Lines.output_colour();
    assert_eq!(
        map.faces.iter().filter(|f| f.colour == lines).count(),
        1,
        "the ring and the line across it are one lines face"
    );
}

#[test]
fn two_colours_the_darker_is_lines_with_a_warning() {
    for (name, dark, light) in [
        ("navy-on-cream", "#1a2b6e", "#f3e9c0"),
        ("grey-on-white", "#cccccc", "#ffffff"),
    ] {
        let (art, inv) = read(name, &ColourRoles::default());
        let inv = inv.unwrap();
        assert_eq!(inv.verdict, Verdict::Ready, "{name}");
        assert!(!inv.black_and_white, "{name}: warns");
        assert_eq!(
            colours(&inv),
            [
                (dark.into(), Role::Lines, Role::Lines),
                (light.into(), Role::Base, Role::Base),
            ],
            "{name}"
        );
        let map = recolour(&InHouseVectorStages, &art, &inv).unwrap();
        assert_two_roles(&art, &map, name);
    }
}

#[test]
fn two_colours_of_equal_lightness_need_a_choice() {
    let (_, inv) = read("equal-lightness", &ColourRoles::default());
    let inv = inv.unwrap();
    assert_eq!(inv.verdict, Verdict::NeedsChoice);
    assert_eq!(
        colours(&inv),
        [
            ("#0000ff".into(), Role::Base, Role::Base),
            ("#ff0000".into(), Role::Base, Role::Base),
        ],
        "both sit at exactly 0.50"
    );
}

#[test]
fn one_black_colour_is_all_lines() {
    let (art, inv) = read("one-colour", &ColourRoles::default());
    let inv = inv.unwrap();
    assert_eq!(inv.verdict, Verdict::Ready);
    assert!(inv.black_and_white, "black only needs no warning");
    assert_eq!(
        colours(&inv),
        [("#000000".into(), Role::Lines, Role::Lines)]
    );
    let map = recolour(&InHouseVectorStages, &art, &inv).unwrap();
    assert_two_roles(&art, &map, "one colour");
}

#[test]
fn one_light_colour_needs_a_choice() {
    let (_, inv) = read("one-light-colour", &ColourRoles::default());
    let inv = inv.unwrap();
    assert_eq!(inv.verdict, Verdict::NeedsChoice, "it would leave no lines");
    assert!(!inv.black_and_white);
    assert_eq!(colours(&inv), [("#dddddd".into(), Role::Base, Role::Base)]);
}

#[test]
fn more_colours_need_a_choice_suggested_by_lightness() {
    let (_, inv) = read("four-colours", &ColourRoles::default());
    let inv = inv.unwrap();
    assert_eq!(inv.verdict, Verdict::NeedsChoice);
    assert!(!inv.black_and_white);
    assert_eq!(
        colours(&inv),
        [
            ("#000000".into(), Role::Lines, Role::Lines),
            ("#0000ff".into(), Role::Base, Role::Base),
            ("#ff0000".into(), Role::Base, Role::Base),
            ("#ffffff".into(), Role::Base, Role::Base),
        ]
    );
}

#[test]
fn user_roles_override_every_suggestion() {
    let (art, auto) = read("four-colours", &ColourRoles::default());
    let auto = auto.unwrap();
    let flip = |role| match role {
        Role::Lines => Role::Base,
        Role::Base => Role::Lines,
    };
    let mut roles = ColourRoles::default();
    for c in &auto.colours {
        roles.set(c.colour, flip(c.suggested));
    }
    let (_, inv) = read("four-colours", &roles);
    let inv = inv.unwrap();
    assert_eq!(inv.verdict, Verdict::Ready);
    for c in &inv.colours {
        assert_eq!(c.chosen, flip(c.suggested), "{}", hex(c.display));
    }
    let map = recolour(&InHouseVectorStages, &art, &inv).unwrap();
    assert_two_roles(&art, &map, "flipped");

    for c in &auto.colours {
        roles.set(c.colour, Role::Lines);
    }
    let (_, all_lines) = read("four-colours", &roles);
    let all_lines = all_lines.unwrap();
    assert_eq!(all_lines.verdict, Verdict::Ready, "all lines is allowed");
    let map = recolour(&InHouseVectorStages, &art, &all_lines).unwrap();
    assert_two_roles(&art, &map, "all lines");

    for c in &auto.colours {
        roles.set(c.colour, Role::Base);
    }
    let (_, all_base) = read("four-colours", &roles);
    let all_base = all_base.unwrap();
    assert_eq!(all_base.verdict, Verdict::NeedsChoice);
    let err = recolour(&InHouseVectorStages, &art, &all_base).unwrap_err();
    assert!(
        err.to_string()
            .contains("at least one colour must be lines"),
        "{err}"
    );
}

#[test]
fn near_identical_fills_are_one_colour() {
    let (_, inv) = read("near-identical", &ColourRoles::default());
    let inv = inv.unwrap();
    assert_eq!(inv.colours.len(), 2, "{:?}", colours(&inv));
    assert_eq!(inv.verdict, Verdict::Ready);
    let lines: Vec<_> = inv
        .colours
        .iter()
        .filter(|c| c.chosen == Role::Lines)
        .collect();
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].display, Rgb::BLACK, "every near black is black");
}

#[test]
fn content_that_cant_be_printed_is_still_refused() {
    for (name, word) in [
        ("gradient", "gradient"),
        ("text", "text"),
        ("image", "image"),
    ] {
        let err = job(name)
            .pipeline()
            .err()
            .unwrap_or_else(|| panic!("{name}"));
        assert!(matches!(err, Error::InvalidInput(_)), "{name}: {err:?}");
        assert!(
            err.to_string().to_lowercase().contains(word),
            "{name}: the message names it: {err}"
        );
    }
}

#[test]
fn hidden_or_covered_shapes_leave_no_face_and_no_colour() {
    let (art, inv) = read("hidden", &ColourRoles::default());
    let inv = inv.unwrap();
    assert_eq!(
        colours(&inv).into_iter().map(|c| c.0).collect::<Vec<_>>(),
        ["#000000", "#ffffff"]
    );
    assert!(inv.black_and_white);
    assert_eq!(art.fills, [Rgb::WHITE, Rgb::BLACK], "only visible fills");
    let map = recolour(&InHouseVectorStages, &art, &inv).unwrap();
    assert_two_roles(&art, &map, "hidden");
}

#[test]
fn the_same_input_gives_the_same_output() {
    for name in ["black-and-white", "navy-on-cream", "four-colours"] {
        let (art_a, a) = read(name, &ColourRoles::default());
        let (art_b, b) = read(name, &ColourRoles::default());
        let (a, b) = (a.unwrap(), b.unwrap());
        assert_eq!(a, b, "{name}: inventory");
        if a.verdict == Verdict::Ready {
            assert_eq!(
                recolour(&InHouseVectorStages, &art_a, &a).unwrap(),
                recolour(&InHouseVectorStages, &art_b, &b).unwrap(),
                "{name}: faces"
            );
        }
    }
}
