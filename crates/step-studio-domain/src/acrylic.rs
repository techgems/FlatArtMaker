//! The acrylic applet's types (`specs/acrylic-flat-to-paint.md`): the two
//! roles a colour of the input can take, the user's choice of roles, the
//! colour inventory the pre-screen shows, and the applet's settings.
//!
//! The output has exactly two colours, fixed: [`Role::Base`] white and
//! [`Role::Lines`] black (spec, "Goal"). Reading the input's colours into
//! roles is the only colour decision.

use crate::bounded::bounded_f64;
use crate::settings::{CurveTolerance, LayerHeight, PrintScale};
use crate::{
    ColourMapping, ColourName, Error, Lightness, Mm, Oklab, OutputColour, OutputColourId,
    OutputPalette, Px, PxPoint, Result, Rgb,
};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

bounded_f64!(
    /// B, the acrylic base height. At least 1 mm: the base is what gets
    /// painted, so it is never left out (spec, "Output model").
    BaseHeight(Mm), "base height", min = 1.0, min_inclusive = true, max = LayerHeight::MAX
);

impl BaseHeight {
    /// The same height as a [`LayerHeight`], which every base height is.
    pub fn layer_height(self) -> LayerHeight {
        LayerHeight::new_unchecked(self.0)
    }
}

bounded_f64!(
    /// The pre-screen's brightness slider: a colour whose HSL lightness is
    /// below it is suggested as [`Role::Lines`]; at or above it, as
    /// [`Role::Base`] (spec, "Colours" and "Pre-screen"). Saved with the
    /// project; 0.50 until the user moves it.
    BrightnessCutoff(Lightness), "brightness cutoff", min = 0.0, min_inclusive = true, max = 1.0
);

impl BrightnessCutoff {
    /// The spec's 0.50: a fully saturated red, blue or yellow sits exactly
    /// there, and so is suggested as base.
    pub const DEFAULT: Self = Self::new_unchecked(0.5);
}

impl Default for BrightnessCutoff {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// What a colour of the input becomes in the output.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[serde(rename_all = "camelCase")]
pub enum Role {
    /// Black, raised from B to B + C: the lines that hold the paint back.
    Lines,
    /// White: the base's top face, painted by hand after printing.
    Base,
}

impl Role {
    /// The suggestion for a colour of this HSL lightness: lines below the
    /// `cutoff`, base at or above it.
    pub fn suggested(lightness: f64, cutoff: BrightnessCutoff) -> Self {
        if lightness < cutoff.get().0 {
            Self::Lines
        } else {
            Self::Base
        }
    }

    /// The fixed output colour this role prints in.
    pub fn display(self) -> Rgb {
        match self {
            Self::Lines => Rgb::BLACK,
            Self::Base => Rgb::WHITE,
        }
    }

    /// This role's colour in [`Role::palette`].
    pub fn output_colour(self) -> OutputColourId {
        match self {
            Self::Base => OutputColourId(0),
            Self::Lines => OutputColourId(1),
        }
    }

    /// The fixed two-colour palette every acrylic output uses: white first
    /// (slot 1, the base's colour), then black (slot 2, the lines). The base
    /// part keeps its reserved name `Base`; the white colour is `White`,
    /// because an output colour can't take that name.
    pub fn palette() -> OutputPalette {
        let colour = |role: Self, name: &str| OutputColour {
            id: role.output_colour(),
            name: ColourName::new(name).expect("a valid fixed name"),
            display: role.display(),
        };
        OutputPalette::new(
            vec![colour(Self::Base, "White"), colour(Self::Lines, "Lines")],
            Some(Self::Base.output_colour()),
        )
        .expect("a valid fixed palette")
    }
}

/// One choice of role: a detected colour, by its identity, and its role.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct RoleChoice {
    /// The detected colour's OKLab value, which is its stable ID.
    pub colour: Oklab,
    pub role: Role,
}

/// The user's role choices. A detected colour with no choice takes the
/// engine's decision. Keyed by the detected colour's OKLab value, so the
/// choices of a saved project survive detecting the colours again.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(type = "RoleChoice[]"))]
#[serde(try_from = "Vec<RoleChoice>", into = "Vec<RoleChoice>")]
pub struct ColourRoles {
    choices: Vec<RoleChoice>,
}

impl ColourRoles {
    /// Fails when a colour is chosen twice.
    pub fn new(choices: Vec<RoleChoice>) -> Result<Self> {
        let mut seen = HashSet::new();
        for choice in &choices {
            if !seen.insert(choice.colour) {
                return Err(Error::InvalidValue {
                    what: "colour roles",
                    reason: format!("colour {:?} has two roles", choice.colour),
                });
            }
        }
        Ok(Self { choices })
    }

    pub fn choices(&self) -> &[RoleChoice] {
        &self.choices
    }

    /// The role chosen for `colour`, if any.
    pub fn get(&self, colour: Oklab) -> Option<Role> {
        self.choices
            .iter()
            .find(|c| c.colour == colour)
            .map(|c| c.role)
    }

    /// Chooses `role` for `colour`, replacing any earlier choice.
    pub fn set(&mut self, colour: Oklab, role: Role) {
        match self.choices.iter_mut().find(|c| c.colour == colour) {
            Some(choice) => choice.role = role,
            None => self.choices.push(RoleChoice { colour, role }),
        }
    }
}

impl TryFrom<Vec<RoleChoice>> for ColourRoles {
    type Error = Error;
    fn try_from(choices: Vec<RoleChoice>) -> Result<Self> {
        Self::new(choices)
    }
}

impl From<ColourRoles> for Vec<RoleChoice> {
    fn from(roles: ColourRoles) -> Self {
        roles.choices
    }
}

/// One detected colour, as the pre-screen shows it.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct InventoryColour {
    /// The detected colour's OKLab value, which is its stable ID.
    pub colour: Oklab,
    /// The detected colour as sRGB, for its swatch.
    pub display: Rgb,
    /// Its share of the visible area, from 0 to 1.
    pub share: f64,
    /// Its HSL lightness, from 0 to 1: what the brightness slider is
    /// compared with, so the pre-screen can redraw without the engine.
    pub lightness: f64,
    /// The engine's decision: by darkness for exactly two colours of
    /// different lightness, otherwise by [`Role::suggested`] at the
    /// settings' [`BrightnessCutoff`].
    pub suggested: Role,
    /// The user's choice, or the suggestion when there is none.
    pub chosen: Role,
}

/// Whether the model can be built without asking the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[serde(rename_all = "camelCase")]
pub enum Verdict {
    /// Every role is decided and at least one colour is lines: build now.
    Ready,
    /// The user must choose roles in the pre-screen.
    NeedsChoice,
}

/// An SVG's detected colours and what the engine makes of them.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[serde(rename_all = "camelCase")]
pub struct ColourInventory {
    /// Entry `n` is detected label `n`, as in the detected palette. The
    /// pre-screen orders its rows itself.
    pub colours: Vec<InventoryColour>,
    pub verdict: Verdict,
    /// Every detected colour is exactly black or white. Anything else gets
    /// the colour warning.
    pub black_and_white: bool,
}

impl ColourInventory {
    /// The chosen roles as a mapping onto [`Role::palette`]. Fails when no
    /// colour is lines, because the model would have nothing raised.
    pub fn mapping(&self) -> Result<ColourMapping> {
        if !self.colours.iter().any(|c| c.chosen == Role::Lines) {
            return Err(Error::InvalidInput(
                "no colour is set as lines: at least one colour must be lines, \
                 or the model has nothing raised to hold the paint back"
                    .into(),
            ));
        }
        Ok(ColourMapping {
            targets: self
                .colours
                .iter()
                .map(|c| c.chosen.output_colour())
                .collect(),
        })
    }
}

/// A gap in the lines' outline: an opening, narrow or wide, with an
/// outside area behind it that would get no base
/// (`specs/acrylic-flat-to-paint.md`, "Gaps").
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct Gap {
    /// The middle of the opening, in source pixels from the art's top left.
    pub at: PxPoint,
    /// The area cut off behind it, in square source pixels: the part
    /// farther than the gap width from the outside, walking through outside.
    pub behind: f64,
}

/// What counts as a gap. Fixed by the spec, so not a user setting.
#[derive(Debug, Clone, Copy, PartialEq, Hash)]
pub struct GapSettings {
    /// Openings up to this wide close.
    pub width: Px,
    /// An area behind a gap smaller than this, in square source pixels, is
    /// not a gap: noise from sampling near-touching shapes for narrow gaps,
    /// a shallow notch or bay for wide ones.
    pub min_behind: Px,
}

impl GapSettings {
    /// Narrow gaps: 5 px of the 1024 px image space, and a 5 × 5 px floor.
    pub const NARROW: Self = Self {
        width: Px(5.0),
        min_behind: Px(25.0),
    };

    /// Wide breaks, an outline left unfinished: 120 px of the 1024 px image
    /// space, and a floor of 10,000 px², about 1% of a square image.
    pub const WIDE: Self = Self {
        width: Px(120.0),
        min_behind: Px(10_000.0),
    };
}

/// All the acrylic applet's settings. Versioned like flat art's
/// `Settings`: deserialising accepts every version so far.
#[derive(Debug, Clone, PartialEq, Hash, Serialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[serde(rename_all = "camelCase")]
pub struct AcrylicSettings {
    pub version: u32,
    /// C: the height of the lines above the base.
    pub line_height: LayerHeight,
    /// B: the base height. At least 1 mm: the base is what gets painted.
    pub base_height: BaseHeight,
    pub scale: PrintScale,
    /// Put the base under areas inside the lines that count as outside.
    pub fill_base_holes: bool,
    pub curve_tolerance: CurveTolerance,
    /// The user's role choices. Empty until the user makes one.
    pub roles: ColourRoles,
    /// Where the pre-screen's brightness slider sits: colours darker than
    /// it are suggested as lines.
    pub brightness_cutoff: BrightnessCutoff,
}

impl AcrylicSettings {
    pub const CURRENT_VERSION: u32 = 1;

    /// The spec's defaults, and flat art's where it gives none, for art
    /// whose size gives `scale`.
    pub fn with_defaults(scale: PrintScale) -> Self {
        Self {
            version: Self::CURRENT_VERSION,
            line_height: LayerHeight::new_unchecked(1.0),
            base_height: BaseHeight::new_unchecked(3.4),
            scale,
            fill_base_holes: true,
            curve_tolerance: CurveTolerance::new_unchecked(0.02),
            roles: ColourRoles::default(),
            brightness_cutoff: BrightnessCutoff::DEFAULT,
        }
    }
}

impl<'de> Deserialize<'de> for AcrylicSettings {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let saved = SavedAcrylicSettings::deserialize(deserializer)?;
        if saved.version == 0 || saved.version > Self::CURRENT_VERSION {
            return Err(serde::de::Error::custom(format!(
                "unknown acrylic settings version {}",
                saved.version
            )));
        }
        Ok(Self {
            version: Self::CURRENT_VERSION,
            line_height: saved.line_height,
            base_height: saved.base_height,
            scale: saved.scale,
            fill_base_holes: saved.fill_base_holes,
            curve_tolerance: saved.curve_tolerance,
            roles: saved.roles,
            brightness_cutoff: saved.brightness_cutoff,
        })
    }
}

/// `AcrylicSettings` as saved by any version so far.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SavedAcrylicSettings {
    version: u32,
    line_height: LayerHeight,
    base_height: BaseHeight,
    scale: PrintScale,
    fill_base_holes: bool,
    curve_tolerance: CurveTolerance,
    #[serde(default)]
    roles: ColourRoles,
    /// Projects saved before the slider existed have none: 0.50.
    #[serde(default)]
    brightness_cutoff: BrightnessCutoff,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Mm, MmPerPx};

    fn scale() -> PrintScale {
        PrintScale::new(MmPerPx(0.1)).unwrap()
    }

    fn lab(l: f64) -> Oklab {
        Oklab::new(l, 0.0, 0.0).unwrap()
    }

    #[test]
    fn the_palette_is_white_then_black_and_nothing_else() {
        let palette = Role::palette();
        let displays: Vec<Rgb> = palette.colours().iter().map(|c| c.display).collect();
        assert_eq!(displays, [Rgb::WHITE, Rgb::BLACK]);
        assert_eq!(palette.base(), Some(Role::Base.output_colour()));
        let slot = |role: Role| palette.slot(role.output_colour(), |_| true).unwrap();
        assert_eq!((slot(Role::Base).get(), slot(Role::Lines).get()), (1, 2));
    }

    #[test]
    fn the_suggestion_splits_at_half_lightness_by_default() {
        let half = BrightnessCutoff::default();
        assert_eq!(half.get(), Lightness(0.5));
        assert_eq!(Role::suggested(0.499, half), Role::Lines);
        assert_eq!(Role::suggested(0.5, half), Role::Base);
        assert_eq!(Role::suggested(0.0, half), Role::Lines);
        assert_eq!(Role::suggested(1.0, half), Role::Base);
    }

    #[test]
    fn the_brightness_cutoff_moves_the_split() {
        let cutoff = |v| BrightnessCutoff::new(Lightness(v)).unwrap();
        assert_eq!(Role::suggested(0.4, cutoff(0.3)), Role::Base);
        assert_eq!(Role::suggested(0.4, cutoff(0.41)), Role::Lines);
        assert_eq!(
            Role::suggested(0.0, cutoff(0.0)),
            Role::Base,
            "0: nothing is lines"
        );
        assert_eq!(Role::suggested(0.99, cutoff(1.0)), Role::Lines);
        assert_eq!(
            Role::suggested(1.0, cutoff(1.0)),
            Role::Base,
            "white stays base"
        );
        assert!(BrightnessCutoff::new(Lightness(-0.01)).is_err());
        assert!(BrightnessCutoff::new(Lightness(1.01)).is_err());
        assert!(BrightnessCutoff::new(Lightness(f64::NAN)).is_err());
    }

    #[test]
    fn roles_reject_a_colour_chosen_twice() {
        let twice = vec![
            RoleChoice {
                colour: lab(0.2),
                role: Role::Lines,
            },
            RoleChoice {
                colour: lab(0.2),
                role: Role::Base,
            },
        ];
        assert!(ColourRoles::new(twice.clone()).is_err());
        let json = serde_json::to_string(&twice).unwrap();
        assert!(serde_json::from_str::<ColourRoles>(&json).is_err());
    }

    #[test]
    fn setting_a_role_replaces_the_earlier_choice() {
        let mut roles = ColourRoles::default();
        roles.set(lab(0.2), Role::Lines);
        roles.set(lab(0.2), Role::Base);
        assert_eq!(roles.choices().len(), 1);
        assert_eq!(roles.get(lab(0.2)), Some(Role::Base));
        assert_eq!(roles.get(lab(0.3)), None);
    }

    #[test]
    fn defaults_are_valid_and_fill_holes() {
        let s = AcrylicSettings::with_defaults(scale());
        assert!(LayerHeight::new(s.line_height.get()).is_ok());
        assert!(BaseHeight::new(s.base_height.get()).is_ok());
        assert!(CurveTolerance::new(s.curve_tolerance.get()).is_ok());
        assert!(s.fill_base_holes);
        assert!(s.roles.choices().is_empty());
    }

    #[test]
    fn the_base_is_at_least_one_mm() {
        assert!(BaseHeight::new(Mm(0.99)).is_err());
        let one = BaseHeight::new(Mm(1.0)).unwrap();
        assert_eq!(one.layer_height().get(), Mm(1.0));
        assert!(BaseHeight::new(Mm(LayerHeight::MAX)).is_ok());
        assert!(BaseHeight::new(Mm(LayerHeight::MAX + 0.1)).is_err());
    }

    #[test]
    fn settings_round_trip_through_json() {
        let mut s = AcrylicSettings::with_defaults(scale());
        s.roles.set(lab(0.7), Role::Lines);
        s.line_height = LayerHeight::new(Mm(0.6)).unwrap();
        s.brightness_cutoff = BrightnessCutoff::new(Lightness(0.62)).unwrap();
        let json = serde_json::to_string(&s).unwrap();
        assert_eq!(serde_json::from_str::<AcrylicSettings>(&json).unwrap(), s);
    }

    #[test]
    fn settings_saved_before_the_slider_open_at_half() {
        let mut json = serde_json::to_value(AcrylicSettings::with_defaults(scale())).unwrap();
        json.as_object_mut().unwrap().remove("brightnessCutoff");
        let s: AcrylicSettings = serde_json::from_value(json).unwrap();
        assert_eq!(s.brightness_cutoff, BrightnessCutoff::DEFAULT);
    }

    #[test]
    fn deserialising_rejects_invalid_values() {
        let good = serde_json::to_value(AcrylicSettings::with_defaults(scale())).unwrap();
        for (field, bad) in [
            ("baseHeight", serde_json::Value::Null),
            ("baseHeight", 0.0.into()),
            ("baseHeight", 0.99.into()),
            ("baseHeight", 10.5.into()),
            ("lineHeight", (-1.0).into()),
            ("scale", 0.0.into()),
            ("curveTolerance", 5.0.into()),
            ("brightnessCutoff", 1.5.into()),
            ("brightnessCutoff", (-0.1).into()),
            ("version", 0.into()),
            ("version", 99.into()),
        ] {
            let mut json = good.clone();
            json[field] = bad.clone();
            assert!(
                serde_json::from_value::<AcrylicSettings>(json).is_err(),
                "{field} = {bad}"
            );
        }
    }

    #[test]
    fn mapping_refuses_no_lines() {
        let entry = |chosen| InventoryColour {
            colour: lab(0.5),
            display: Rgb::WHITE,
            share: 0.5,
            lightness: 1.0,
            suggested: chosen,
            chosen,
        };
        let mut inventory = ColourInventory {
            colours: vec![entry(Role::Base), entry(Role::Base)],
            verdict: Verdict::NeedsChoice,
            black_and_white: false,
        };
        let err = inventory.mapping().unwrap_err();
        assert!(
            err.to_string()
                .contains("at least one colour must be lines")
        );
        inventory.colours[1].chosen = Role::Lines;
        let mapping = inventory.mapping().unwrap();
        assert_eq!(
            mapping.targets,
            [Role::Base.output_colour(), Role::Lines.output_colour()]
        );
    }
}
