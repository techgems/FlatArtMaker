//! Colour types.

use crate::units::float_bits;
use crate::{DeltaE, Error, Result};
use serde::{Deserialize, Serialize};
use std::hash::{Hash, Hasher};

/// An sRGB colour with no alpha, used for display colours.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const BLACK: Self = Self { r: 0, g: 0, b: 0 };
    pub const WHITE: Self = Self {
        r: 255,
        g: 255,
        b: 255,
    };

    /// HSL lightness: the mean of the brightest and darkest channel, 0–1.
    pub fn hsl_lightness(self) -> f64 {
        let max = self.r.max(self.g).max(self.b);
        let min = self.r.min(self.g).min(self.b);
        (f64::from(max) + f64::from(min)) / 510.0
    }
}

/// An sRGB pixel with straight (not premultiplied) alpha.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

/// A colour in OKLab. Always finite, so it can be compared and hashed exactly.
///
/// A detected colour's OKLab value is its stable ID (SPEC "Stable IDs").
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "OklabRepr", into = "OklabRepr")]
pub struct Oklab {
    l: f64,
    a: f64,
    b: f64,
}

impl Oklab {
    /// Fails when a component is NaN or infinite.
    pub fn new(l: f64, a: f64, b: f64) -> Result<Self> {
        if l.is_finite() && a.is_finite() && b.is_finite() {
            // `+ 0.0` turns -0.0 into 0.0, so equal colours have equal bits.
            Ok(Self {
                l: l + 0.0,
                a: a + 0.0,
                b: b + 0.0,
            })
        } else {
            Err(Error::InvalidValue {
                what: "OKLab colour",
                reason: format!("components must be finite, got ({l}, {a}, {b})"),
            })
        }
    }

    pub fn l(self) -> f64 {
        self.l
    }

    pub fn a(self) -> f64 {
        self.a
    }

    pub fn b(self) -> f64 {
        self.b
    }

    /// The colour difference used by every ΔE setting.
    pub fn delta_e(self, other: Self) -> DeltaE {
        let (dl, da, db) = (self.l - other.l, self.a - other.a, self.b - other.b);
        DeltaE(100.0 * (dl * dl + da * da + db * db).sqrt())
    }

    /// The nearest displayable sRGB colour; out-of-gamut channels are
    /// clamped. After Björn Ottosson's reference implementation.
    pub fn to_rgb(self) -> Rgb {
        let (lightness, a, b) = (self.l, self.a, self.b);
        let l = (lightness + 0.396_337_777_4 * a + 0.215_803_757_3 * b).powi(3);
        let m = (lightness - 0.105_561_345_8 * a - 0.063_854_172_8 * b).powi(3);
        let s = (lightness - 0.089_484_177_5 * a - 1.291_485_548_0 * b).powi(3);
        let linear = [
            4.076_741_662_1 * l - 3.307_711_591_3 * m + 0.230_969_929_2 * s,
            -1.268_438_004_6 * l + 2.609_757_401_1 * m - 0.341_319_396_5 * s,
            -0.004_196_086_3 * l - 0.703_418_614_7 * m + 1.707_614_701_0 * s,
        ];
        let [r, g, b] = linear.map(|c| (to_gamma(c.clamp(0.0, 1.0)) * 255.0).round() as u8);
        Rgb { r, g, b }
    }
}

fn to_gamma(c: f64) -> f64 {
    if c <= 0.003_130_8 {
        12.92 * c
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

impl Eq for Oklab {}

impl Hash for Oklab {
    fn hash<H: Hasher>(&self, state: &mut H) {
        float_bits(self.l).hash(state);
        float_bits(self.a).hash(state);
        float_bits(self.b).hash(state);
    }
}

#[derive(Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(tsify::Tsify))]
#[cfg_attr(feature = "tsify", tsify(rename = "Oklab"))]
struct OklabRepr {
    l: f64,
    a: f64,
    b: f64,
}

impl TryFrom<OklabRepr> for Oklab {
    type Error = Error;
    fn try_from(repr: OklabRepr) -> Result<Self> {
        Self::new(repr.l, repr.a, repr.b)
    }
}

impl From<Oklab> for OklabRepr {
    fn from(colour: Oklab) -> Self {
        Self {
            l: colour.l,
            a: colour.a,
            b: colour.b,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hsl_lightness_is_the_mean_of_max_and_min() {
        let rgb = |r, g, b| Rgb { r, g, b };
        assert_eq!(Rgb::BLACK.hsl_lightness(), 0.0);
        assert_eq!(Rgb::WHITE.hsl_lightness(), 1.0);
        for saturated in [rgb(255, 0, 0), rgb(0, 0, 255), rgb(255, 255, 0)] {
            assert_eq!(saturated.hsl_lightness(), 0.5, "{saturated:?}");
        }
        assert!((rgb(0x1a, 0x2b, 0x6e).hsl_lightness() - 136.0 / 510.0).abs() < 1e-12);
    }

    #[test]
    fn oklab_to_rgb_matches_reference_values_and_clamps() {
        let at = |l, a, b| Oklab::new(l, a, b).unwrap().to_rgb();
        assert_eq!(at(0.0, 0.0, 0.0), Rgb::BLACK);
        assert_eq!(at(1.0, 0.0, 0.0), Rgb::WHITE);
        // Ottosson's reference value for sRGB red.
        assert_eq!(
            at(0.627_955, 0.224_863, 0.125_846),
            Rgb { r: 255, g: 0, b: 0 }
        );
        assert_eq!(at(1.5, 0.0, 0.0), Rgb::WHITE, "out of gamut clamps");
        assert_eq!(at(-0.5, 0.0, 0.0), Rgb::BLACK, "out of gamut clamps");
    }

    #[test]
    fn rejects_non_finite_oklab() {
        assert!(Oklab::new(f64::NAN, 0.0, 0.0).is_err());
        assert!(Oklab::new(0.5, f64::INFINITY, 0.0).is_err());
    }

    #[test]
    fn negative_zero_equals_zero() {
        let a = Oklab::new(0.5, -0.0, 0.0).unwrap();
        let b = Oklab::new(0.5, 0.0, 0.0).unwrap();
        assert_eq!(a, b);
        assert_eq!(a.a().to_bits(), b.a().to_bits());
    }

    #[test]
    fn delta_e_is_scaled_euclidean_distance() {
        let a = Oklab::new(0.5, 0.0, 0.0).unwrap();
        let b = Oklab::new(0.5, 0.03, 0.04).unwrap();
        assert!((a.delta_e(b).0 - 5.0).abs() < 1e-9);
    }

    #[test]
    fn deserialising_rejects_non_finite() {
        let bad = r#"{"l":1e999,"a":0,"b":0}"#;
        assert!(serde_json::from_str::<Oklab>(bad).is_err());
    }
}
