//! Reading an SVG's detected colours as lines or base
//! (`specs/acrylic-flat-to-paint.md`, "From an SVG" → "Colours").
//!
//! Flat art's stages do the rest: its colour detection groups the fills
//! into detected colours, and its recolouring merges neighbouring faces of
//! one role, given the roles as a [`ColourMapping`](step_studio_domain::ColourMapping)
//! onto the two fixed output colours.

use step_studio_domain::{
    BorderMap, BrightnessCutoff, ColourInventory, ColourRoles, DetectedPalette, Error,
    InventoryColour, Result, Rgb, Role, VectorArt, Verdict,
};
use step_studio_ports::VectorStages;

/// What the engine makes of the detected colours, with the user's `roles`
/// applied and suggestions split at `cutoff`. Pure: the same palette and roles give the same inventory.
///
/// - No colour (nothing visible) is an error.
/// - One colour: [`Role::suggested`] at `cutoff` decides. `Ready` when dark, as in line
///   art drawn in black only; a light colour leaves no lines.
/// - Exactly two of different HSL lightness: the darker is lines and the
///   lighter base, whatever [`Role::suggested`] says. `Ready`.
/// - Otherwise each colour is suggested by its lightness against `cutoff`, and the verdict
///   is `Ready` only once the user has chosen a role for every colour.
/// - A choice that leaves no colour as lines is never `Ready`.
pub fn inventory(
    palette: &DetectedPalette,
    roles: &ColourRoles,
    cutoff: BrightnessCutoff,
) -> Result<ColourInventory> {
    let colours = palette.colours();
    if colours.is_empty() {
        return Err(Error::InvalidInput(
            "the SVG has nothing visible to print".into(),
        ));
    }
    let displays: Vec<Rgb> = colours.iter().map(|c| c.colour.to_rgb()).collect();
    let lightness: Vec<f64> = displays.iter().map(|d| d.hsl_lightness()).collect();
    let by_darkness = match lightness[..] {
        [a, b] if a < b => Some([Role::Lines, Role::Base]),
        [a, b] if a > b => Some([Role::Base, Role::Lines]),
        _ => None,
    };
    let entries: Vec<InventoryColour> = colours
        .iter()
        .enumerate()
        .map(|(i, detected)| {
            let suggested = match by_darkness {
                Some(roles) => roles[i],
                None => Role::suggested(lightness[i], cutoff),
            };
            InventoryColour {
                colour: detected.colour,
                display: displays[i],
                share: palette.coverage(i),
                lightness: lightness[i],
                suggested,
                chosen: roles.get(detected.colour).unwrap_or(suggested),
            }
        })
        .collect();
    let decided = colours.len() == 1
        || by_darkness.is_some()
        || colours.iter().all(|c| roles.get(c.colour).is_some());
    let has_lines = entries.iter().any(|c| c.chosen == Role::Lines);
    let verdict = if decided && has_lines {
        Verdict::Ready
    } else {
        Verdict::NeedsChoice
    };
    let black_and_white = displays.iter().all(|&d| d == Rgb::BLACK || d == Rgb::WHITE);
    Ok(ColourInventory {
        colours: entries,
        verdict,
        black_and_white,
    })
}

/// The art's faces in the two roles: each face takes its colour's chosen
/// role, then neighbouring faces of one role merge (flat art's recolouring,
/// with no paints). Fails when no colour is lines.
pub fn recolour(
    stages: &dyn VectorStages,
    art: &VectorArt,
    inventory: &ColourInventory,
) -> Result<BorderMap> {
    stages.recolour(art, &inventory.mapping()?, &[])
}

#[cfg(test)]
mod tests {
    use super::*;
    use step_studio_domain::{DetectedColour, Oklab};

    /// A neutral grey of OKLab lightness `l`, covering `pixels`.
    fn grey(l: f64, pixels: u64) -> DetectedColour {
        DetectedColour {
            colour: Oklab::new(l, 0.0, 0.0).unwrap(),
            pixels,
        }
    }

    fn palette(colours: Vec<DetectedColour>) -> DetectedPalette {
        DetectedPalette::new(colours).unwrap()
    }

    fn roles(inventory: &ColourInventory, of: fn(&InventoryColour) -> Role) -> Vec<Role> {
        inventory.colours.iter().map(of).collect()
    }

    #[test]
    fn no_colour_is_refused() {
        let none = inventory(
            &palette(vec![]),
            &ColourRoles::default(),
            BrightnessCutoff::DEFAULT,
        )
        .unwrap_err();
        assert!(matches!(none, Error::InvalidInput(_)));
    }

    #[test]
    fn one_colour_the_suggestion_decides() {
        let dark = inventory(
            &palette(vec![grey(0.2, 9)]),
            &ColourRoles::default(),
            BrightnessCutoff::DEFAULT,
        )
        .unwrap();
        assert_eq!(dark.verdict, Verdict::Ready);
        assert_eq!(roles(&dark, |c| c.chosen), [Role::Lines]);
        assert!(!dark.black_and_white, "one dark grey isn't black and white");
        let light = palette(vec![grey(0.9, 9)]);
        let auto = inventory(&light, &ColourRoles::default(), BrightnessCutoff::DEFAULT).unwrap();
        assert_eq!(auto.verdict, Verdict::NeedsChoice, "no lines");
        let mut chosen = ColourRoles::default();
        chosen.set(light.colours()[0].colour, Role::Lines);
        let lines = inventory(&light, &chosen, BrightnessCutoff::DEFAULT).unwrap();
        assert_eq!(lines.verdict, Verdict::Ready);
    }

    #[test]
    fn two_colours_the_darker_is_lines_even_both_light() {
        let pair = palette(vec![grey(1.0, 3), grey(0.85, 1)]);
        let inv = inventory(&pair, &ColourRoles::default(), BrightnessCutoff::DEFAULT).unwrap();
        assert_eq!(inv.verdict, Verdict::Ready);
        assert_eq!(roles(&inv, |c| c.chosen), [Role::Base, Role::Lines]);
        assert!(!inv.black_and_white);
        assert!((inv.colours[0].share - 0.75).abs() < 1e-12);
    }

    #[test]
    fn exactly_black_and_white_has_no_warning() {
        let pair = palette(vec![grey(0.0, 1), grey(1.0, 1)]);
        let inv = inventory(&pair, &ColourRoles::default(), BrightnessCutoff::DEFAULT).unwrap();
        assert_eq!(inv.verdict, Verdict::Ready);
        assert!(inv.black_and_white);
    }

    #[test]
    fn user_roles_override_and_decide_three_colours() {
        let three = palette(vec![grey(0.2, 1), grey(0.5, 1), grey(0.9, 1)]);
        let auto = inventory(&three, &ColourRoles::default(), BrightnessCutoff::DEFAULT).unwrap();
        assert_eq!(auto.verdict, Verdict::NeedsChoice);
        let mut chosen = ColourRoles::default();
        for c in three.colours() {
            chosen.set(c.colour, Role::Lines);
        }
        let all_lines = inventory(&three, &chosen, BrightnessCutoff::DEFAULT).unwrap();
        assert_eq!(all_lines.verdict, Verdict::Ready);
        assert_eq!(roles(&all_lines, |c| c.chosen), [Role::Lines; 3]);
        for c in three.colours() {
            chosen.set(c.colour, Role::Base);
        }
        let all_base = inventory(&three, &chosen, BrightnessCutoff::DEFAULT).unwrap();
        assert_eq!(all_base.verdict, Verdict::NeedsChoice);
        assert!(all_base.mapping().is_err());
    }

    #[test]
    fn user_roles_override_the_two_colour_rule() {
        let pair = palette(vec![grey(0.0, 1), grey(1.0, 1)]);
        let mut chosen = ColourRoles::default();
        chosen.set(pair.colours()[1].colour, Role::Lines);
        let inv = inventory(&pair, &chosen, BrightnessCutoff::DEFAULT).unwrap();
        assert_eq!(roles(&inv, |c| c.chosen), [Role::Lines, Role::Lines]);
        assert_eq!(roles(&inv, |c| c.suggested), [Role::Lines, Role::Base]);
        assert_eq!(inv.verdict, Verdict::Ready);
    }

    #[test]
    fn the_brightness_cutoff_moves_the_suggestions_not_the_choices() {
        let three = palette(vec![grey(0.2, 1), grey(0.5, 1), grey(0.9, 1)]);
        let low = BrightnessCutoff::new(step_studio_domain::Lightness(0.0)).unwrap();
        let high = BrightnessCutoff::new(step_studio_domain::Lightness(0.95)).unwrap();
        let none = ColourRoles::default();
        let nothing = inventory(&three, &none, low).unwrap();
        assert_eq!(roles(&nothing, |c| c.suggested), [Role::Base; 3]);
        assert_eq!(nothing.verdict, Verdict::NeedsChoice);
        let all = inventory(&three, &none, high).unwrap();
        assert_eq!(roles(&all, |c| c.suggested), [Role::Lines; 3]);
        assert_eq!(all.verdict, Verdict::NeedsChoice, "three colours still ask");
        let mut chosen = ColourRoles::default();
        chosen.set(three.colours()[2].colour, Role::Base);
        let kept = inventory(&three, &chosen, high).unwrap();
        assert_eq!(
            roles(&kept, |c| c.chosen),
            [Role::Lines, Role::Lines, Role::Base]
        );
        for c in &kept.colours {
            assert_eq!(c.lightness, c.display.hsl_lightness());
        }
    }

    #[test]
    fn the_same_palette_gives_the_same_inventory() {
        let three = palette(vec![grey(0.3, 2), grey(0.6, 5), grey(0.7, 1)]);
        let a = inventory(&three, &ColourRoles::default(), BrightnessCutoff::DEFAULT).unwrap();
        let b = inventory(&three, &ColourRoles::default(), BrightnessCutoff::DEFAULT).unwrap();
        assert_eq!(a, b);
    }
}
