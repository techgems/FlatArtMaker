//! User settings (SPEC "UI"), and the per-stage settings the ports receive.
//!
//! Every value type rejects invalid values on construction and on deserialising.
//!
//! The load, clean-up, printability and tracing settings belong to pixel
//! stages that flat art no longer uses (SPEC "Crates"): they're kept for
//! the acrylic applet's brightness tracing, and `Settings` doesn't hold them.

use crate::bounded::{bounded_f64, bounded_int};
use crate::{Degrees, Error, Mm, MmPerPx, Px, Result, Rgb};
use serde::{Deserialize, Serialize};

bounded_f64!(
    /// A Z height: the colour layer height C, or the base height B. Never 0 or negative.
    LayerHeight(Mm), "layer height", min = 0.0, min_inclusive = false, max = 10.0
);

bounded_f64!(
    /// The smallest X/Y feature width the printability stage allows.
    MinFeatureWidth(Mm), "minimum feature width", min = 0.25, min_inclusive = true, max = 1.2
);

bounded_f64!(
    /// The X/Y size, stored as mm per source pixel so the aspect ratio can't drift.
    PrintScale(MmPerPx), "print scale", min = 0.0, min_inclusive = false, max = f64::MAX
);

bounded_f64!(
    /// How far a fitted curve may stray from the traced pixel border.
    SmoothingTolerance(Px), "smoothing tolerance", min = 0.1, min_inclusive = true, max = 2.0
);

bounded_f64!(
    /// A turn sharper than this stays a sharp corner.
    CornerThreshold(Degrees), "corner threshold", min = 0.0, min_inclusive = true, max = 180.0
);

bounded_f64!(
    /// How far mesh edges may stray from the curves.
    CurveTolerance(Mm), "curve tolerance", min = 0.005, min_inclusive = true, max = 0.2
);

bounded_int!(
    /// The colour count: how many output colours the user wants. The
    /// automatic mapping merges the most similar detected colours until no
    /// more than this remain.
    /// There's no colour limit: the top only keeps automatic IDs below
    /// `OutputColourId::FIRST_ADDED`.
    OutputColourTarget(u16 as "u16"), "output colour target", min = 1, max = 0x7fff
);

bounded_int!(
    /// Connected blobs smaller than this many pixels are merged away.
    SpeckleArea(u32 as "u32"), "speckle area", min = 0, max = 500
);

bounded_int!(
    /// Label-map cells per source pixel, in each direction.
    TraceUpscale(u8 as "u8"), "trace upscale", min = 1, max = 4
);

impl LayerHeight {
    /// The base height slider's value: 0 means no base.
    pub fn optional(value: Mm) -> Result<Option<Self>> {
        if value.0 == 0.0 {
            Ok(None)
        } else {
            Self::new(value).map(Some)
        }
    }
}

impl PrintScale {
    /// The scale that makes the art's longer side `longest` long.
    pub fn from_longest_side(longest: Mm, width_px: u32, height_px: u32) -> Result<Self> {
        let side = width_px.max(height_px);
        if side == 0 {
            return Err(Error::InvalidValue {
                what: "print scale",
                reason: "the art has no pixels".into(),
            });
        }
        Self::new(MmPerPx(longest.0 / f64::from(side)))
    }

    /// The printed size of an area `width_px` × `height_px` source pixels.
    pub fn size(self, width_px: u32, height_px: u32) -> (Mm, Mm) {
        (
            Mm(self.0 * f64::from(width_px)),
            Mm(self.0 * f64::from(height_px)),
        )
    }
}

/// All user settings. Versioned, so older saved settings can be migrated:
/// deserialising accepts every version so far and returns the current one.
#[derive(Debug, Clone, PartialEq, Hash, Serialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub version: u32,
    /// C: the colour layer height.
    pub colour_height: LayerHeight,
    /// B: the base height. `None` means no base.
    pub base_height: Option<LayerHeight>,
    pub scale: PrintScale,
    pub advanced: Advanced,
}

impl Settings {
    /// 2: image input and its vectorisation settings were dropped, and the
    /// colour count became optional (SPEC "Flat-art projects").
    pub const CURRENT_VERSION: u32 = 2;

    /// The SPEC defaults, for art whose size gives `scale`.
    pub fn with_defaults(scale: PrintScale) -> Self {
        Self {
            version: Self::CURRENT_VERSION,
            colour_height: LayerHeight::new_unchecked(1.0),
            base_height: Some(LayerHeight::new_unchecked(3.4)),
            scale,
            advanced: Advanced::default(),
        }
    }

    /// The automatic mapping's settings for `detected` detected colours.
    /// With no colour count set, the count is `detected`, so nothing merges.
    pub fn mapping(&self, detected: usize) -> Result<MappingSettings> {
        let target = match self.advanced.output_colours {
            Some(count) => count,
            None => {
                let all = detected.clamp(1, usize::from(OutputColourTarget::MAX));
                OutputColourTarget::new(all as u16)?
            }
        };
        Ok(MappingSettings { target })
    }

    pub fn mesh(&self) -> MeshSettings {
        MeshSettings {
            curve_tolerance: self.advanced.curve_tolerance,
        }
    }

    pub fn extrusion(&self) -> Extrusion {
        Extrusion {
            colour: self.colour_height,
            base: self.base_height,
            fill_base_holes: self.advanced.fill_base_holes,
            base_colour_layer: true,
        }
    }
}

impl<'de> Deserialize<'de> for Settings {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        SavedSettings::deserialize(deserializer).map(Self::from)
    }
}

/// `Settings` as saved by any version so far. Fields of settings that no
/// longer exist (version 1's vectorisation and thin-feature settings) are
/// ignored.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SavedSettings {
    version: u32,
    colour_height: LayerHeight,
    base_height: Option<LayerHeight>,
    scale: PrintScale,
    advanced: Advanced,
}

impl From<SavedSettings> for Settings {
    fn from(saved: SavedSettings) -> Self {
        let mut advanced = saved.advanced;
        if saved.version < 2 {
            // Version 1's colour count was never applied to an SVG.
            advanced.output_colours = None;
        }
        Self {
            version: Self::CURRENT_VERSION,
            colour_height: saved.colour_height,
            base_height: saved.base_height,
            scale: saved.scale,
            advanced,
        }
    }
}

/// How the Load stage decides what is outside the piece.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[serde(rename_all = "camelCase")]
pub struct LoadSettings {
    /// Pixels with alpha below this are outside.
    pub alpha_threshold: u8,
    /// For images with no transparency: pixels of this colour are outside.
    pub background: Option<Rgb>,
}

impl Default for LoadSettings {
    fn default() -> Self {
        Self {
            alpha_threshold: 128,
            background: None,
        }
    }
}

/// The collapsed "Advanced" section.
#[derive(Debug, Clone, Copy, PartialEq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[serde(rename_all = "camelCase")]
pub struct Advanced {
    /// The colour count. `None`: not set, so every detected colour is its
    /// own output colour (SPEC "Pipeline", step 4).
    #[serde(default)]
    pub output_colours: Option<OutputColourTarget>,
    pub curve_tolerance: CurveTolerance,
    pub fill_base_holes: bool,
}

impl Default for Advanced {
    fn default() -> Self {
        Self {
            output_colours: None,
            curve_tolerance: CurveTolerance::new_unchecked(0.02),
            fill_base_holes: true,
        }
    }
}

/// Settings for the automatic colour mapping.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MappingSettings {
    /// The colour count: merging stops at this many groups.
    pub target: OutputColourTarget,
}

/// Settings for the clean-up stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CleanUpSettings {
    pub speckle_area: SpeckleArea,
}

/// Settings for the printability stage.
#[derive(Debug, Clone, Copy, PartialEq, Hash)]
pub struct PrintabilitySettings {
    pub upscale: TraceUpscale,
    pub scale: PrintScale,
    pub min_feature: Option<MinFeatureWidth>,
}

/// Settings for `CurveFitter`.
#[derive(Debug, Clone, Copy, PartialEq, Hash)]
pub struct FitSettings {
    pub tolerance: SmoothingTolerance,
    pub corner: CornerThreshold,
}

/// Settings for `BorderTracer`.
#[derive(Debug, Clone, Copy, PartialEq, Hash)]
pub struct TraceSettings {
    pub fit: FitSettings,
}

/// How an SVG becomes image space (SPEC "SVG input").
#[derive(Debug, Clone, Copy, PartialEq, Hash)]
pub struct ReadSettings {
    /// The SVG is scaled so its longest side is this many source pixels.
    pub longest_side: Px,
}

impl ReadSettings {
    /// Fixed, so paint points saved in a project always land in the same place.
    pub const SVG: Self = Self {
        longest_side: Px(1024.0),
    };
}

/// How an SVG's shapes become a shared-border map (SPEC "Pipeline", step 2).
#[derive(Debug, Clone, Copy, PartialEq, Hash)]
pub struct FlattenSettings {
    /// Geometry this close counts as touching.
    pub tolerance: Px,
    /// A face thinner than this (twice its area over its perimeter) is a
    /// sliver and joins the neighbour it shares the most border with.
    pub sliver: Px,
}

impl FlattenSettings {
    pub const SVG: Self = Self {
        tolerance: Px(0.001),
        sliver: Px(0.05),
    };
}

/// Settings for the mesh builder.
#[derive(Debug, Clone, Copy, PartialEq, Hash)]
pub struct MeshSettings {
    pub curve_tolerance: CurveTolerance,
}

/// The Z heights: colour layer from B to B + C, base from 0 to B.
#[derive(Debug, Clone, Copy, PartialEq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[serde(rename_all = "camelCase")]
pub struct Extrusion {
    pub colour: LayerHeight,
    pub base: Option<LayerHeight>,
    pub fill_base_holes: bool,
    /// With a base, whether the base colour's faces also get a colour layer
    /// from B to B + C, like every other colour (flat art). Off, they are
    /// only base, its top face between the other colours (the acrylic
    /// applet). Ignored with no base. Defaults to on.
    #[serde(default = "on")]
    pub base_colour_layer: bool,
}

fn on() -> bool {
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scale() -> PrintScale {
        PrintScale::new(MmPerPx(0.1)).unwrap()
    }

    #[test]
    fn colour_height_cannot_be_zero_or_negative() {
        assert!(LayerHeight::new(Mm(0.0)).is_err());
        assert!(LayerHeight::new(Mm(-1.0)).is_err());
        assert!(LayerHeight::new(Mm(0.05)).is_ok());
        assert!(LayerHeight::new(Mm(10.5)).is_err());
    }

    #[test]
    fn base_height_zero_means_no_base_and_negative_is_rejected() {
        assert_eq!(LayerHeight::optional(Mm(0.0)).unwrap(), None);
        assert!(LayerHeight::optional(Mm(-0.05)).is_err());
        assert!(LayerHeight::optional(Mm(3.4)).unwrap().is_some());
    }

    #[test]
    fn min_feature_width_has_a_floor_of_quarter_mm() {
        assert!(MinFeatureWidth::new(Mm(0.2)).is_err());
        assert!(MinFeatureWidth::new(Mm(0.25)).is_ok());
        assert!(MinFeatureWidth::new(Mm(1.25)).is_err());
    }

    #[test]
    fn values_a_float_step_past_a_bound_are_clamped() {
        let width = MinFeatureWidth::new(Mm(0.25 + 19.0 * 0.05)).unwrap();
        assert_eq!(width.get(), Mm(1.2));
    }

    #[test]
    fn non_finite_values_are_rejected() {
        assert!(LayerHeight::new(Mm(f64::NAN)).is_err());
        assert!(PrintScale::new(MmPerPx(f64::INFINITY)).is_err());
        assert!(PrintScale::new(MmPerPx(0.0)).is_err());
    }

    #[test]
    fn integer_settings_are_range_checked() {
        assert!(OutputColourTarget::new(0).is_err());
        assert!(OutputColourTarget::new(17).is_ok());
        let first_added = crate::OutputColourId::FIRST_ADDED.0;
        assert!(OutputColourTarget::new(first_added - 1).is_ok());
        assert!(OutputColourTarget::new(first_added).is_err());
        assert!(TraceUpscale::new(0).is_err());
        assert!(SpeckleArea::new(501).is_err());
    }

    #[test]
    fn print_scale_keeps_the_aspect_ratio() {
        let scale = PrintScale::from_longest_side(Mm(100.0), 400, 300).unwrap();
        let (x, y) = scale.size(400, 300);
        assert!((x.0 - 100.0).abs() < 1e-9);
        assert!((y.0 - 75.0).abs() < 1e-9);
    }

    #[test]
    fn defaults_are_valid_values() {
        let s = Settings::with_defaults(scale());
        assert!(LayerHeight::new(s.colour_height.get()).is_ok());
        assert!(CurveTolerance::new(s.advanced.curve_tolerance.get()).is_ok());
        assert_eq!(s.advanced.output_colours, None, "no colour count set");
    }

    #[test]
    fn flat_art_raises_the_base_colour_and_saved_extrusions_default_to_it() {
        let extrusion = Settings::with_defaults(scale()).extrusion();
        assert!(extrusion.base_colour_layer);
        let mut json = serde_json::to_value(extrusion).unwrap();
        json.as_object_mut().unwrap().remove("baseColourLayer");
        let read: Extrusion = serde_json::from_value(json).unwrap();
        assert!(read.base_colour_layer);
    }

    #[test]
    fn with_no_colour_count_every_detected_colour_is_kept() {
        let mut s = Settings::with_defaults(scale());
        assert_eq!(s.mapping(13).unwrap().target.get(), 13);
        assert_eq!(s.mapping(0).unwrap().target.get(), 1);
        s.advanced.output_colours = Some(OutputColourTarget::new(4).unwrap());
        assert_eq!(s.mapping(13).unwrap().target.get(), 4);
    }

    /// Version 1, as the app saved it before image input was dropped.
    const VERSION_1: &str = r#"{
        "version": 1, "colourHeight": 1.2, "baseHeight": null, "scale": 0.1,
        "minFeature": 0.25, "load": { "alphaThreshold": 128, "background": null },
        "advanced": {
            "detectedColours": 24, "outputColours": 8, "speckleArea": 16,
            "traceUpscale": 2, "smoothing": 0.5, "corner": 60,
            "curveTolerance": 0.05, "fillBaseHoles": false
        }
    }"#;

    #[test]
    fn version_1_settings_migrate() {
        let s: Settings = serde_json::from_str(VERSION_1).unwrap();
        assert_eq!(s.version, Settings::CURRENT_VERSION);
        assert_eq!(s.colour_height.get(), Mm(1.2));
        assert_eq!(s.base_height, None);
        assert_eq!(s.advanced.curve_tolerance.get(), Mm(0.05));
        assert!(!s.advanced.fill_base_holes);
        assert_eq!(
            s.advanced.output_colours, None,
            "an SVG never used version 1's colour count"
        );
    }

    #[test]
    fn a_current_colour_count_is_kept() {
        let mut s = Settings::with_defaults(scale());
        s.advanced.output_colours = Some(OutputColourTarget::new(5).unwrap());
        let json = serde_json::to_string(&s).unwrap();
        assert_eq!(serde_json::from_str::<Settings>(&json).unwrap(), s);
    }

    #[test]
    fn settings_round_trip_through_json() {
        let settings = Settings::with_defaults(scale());
        let json = serde_json::to_string(&settings).unwrap();
        assert_eq!(serde_json::from_str::<Settings>(&json).unwrap(), settings);
    }

    #[test]
    fn deserialising_rejects_invalid_values() {
        let mut json = serde_json::to_value(Settings::with_defaults(scale())).unwrap();
        json["colourHeight"] = 0.0.into();
        assert!(serde_json::from_value::<Settings>(json.clone()).is_err());
        json["colourHeight"] = 1.0.into();
        json["advanced"]["outputColours"] = 0.into();
        assert!(serde_json::from_value::<Settings>(json.clone()).is_err());
        json["advanced"]["outputColours"] = serde_json::Value::Null;
        json["baseHeight"] = (-1.0).into();
        assert!(serde_json::from_value::<Settings>(json).is_err());
    }
}
