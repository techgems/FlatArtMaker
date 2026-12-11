//! What to make in the acrylic applet, and a pipeline set up to make it.

use crate::wiring;
use step_studio_domain::settings::{LayerHeight, PrintScale};
use step_studio_domain::{
    AcrylicSettings, BaseHeight, ColourInventory, Error, Mm, MmPerPx, Result, Rgb, Role,
};
use step_studio_pipelines::AcrylicPipeline;

/// How far, in sRGB units, a colour given on the command line may be from
/// the detected colour it names. Detected colours group near-identical
/// fills, so the swatch the CLI prints may differ slightly from a fill.
const SAME_COLOUR: f64 = 24.0;

/// One run: the SVG, the settings the CLI exposes, and the roles set on
/// the command line.
#[derive(Debug, Clone)]
pub struct AcrylicJob {
    /// The input SVG (`specs/acrylic-flat-to-paint.md`, "From an SVG").
    pub svg: Vec<u8>,
    /// B in mm, at least 1.
    pub base: f64,
    /// C in mm: the lines' height above the base.
    pub lines: f64,
    /// The art's width in mm.
    pub size_x: f64,
    pub fill_base_holes: bool,
    /// Roles set explicitly, by colour. Every other colour takes the
    /// engine's decision.
    pub roles: Vec<(Rgb, Role)>,
}

impl AcrylicJob {
    /// The spec's defaults for an SVG file.
    pub fn svg(svg: Vec<u8>) -> Self {
        Self {
            svg,
            base: 3.4,
            lines: 1.0,
            size_x: 100.0,
            fill_base_holes: true,
            roles: Vec::new(),
        }
    }

    /// A wired pipeline with the SVG and settings set. The scale comes from
    /// the art's width once the SVG is read; the roles name detected
    /// colours, so they're set once the colours are known.
    pub fn pipeline(&self) -> Result<AcrylicPipeline> {
        if !(self.size_x.is_finite() && self.size_x > 0.0) {
            return Err(Error::InvalidInput(format!(
                "the X size must be above 0 mm, got {}",
                self.size_x
            )));
        }
        let mut pipeline = wiring::acrylic_pipeline()?;
        pipeline.set_svg(self.svg.clone());
        let width = pipeline.bounds()?.width;
        let scale = PrintScale::new(MmPerPx(self.size_x / f64::from(width)))?;
        let mut settings = AcrylicSettings::with_defaults(scale);
        settings.base_height = BaseHeight::new(Mm(self.base))?;
        settings.line_height = LayerHeight::new(Mm(self.lines))?;
        settings.fill_base_holes = self.fill_base_holes;
        pipeline.set_settings(settings.clone());
        let inventory = pipeline.inventory()?.clone();
        for &(rgb, role) in &self.roles {
            settings.roles.set(named(&inventory, rgb)?, role);
        }
        pipeline.set_settings(settings);
        Ok(pipeline)
    }
}

/// `#rrggbb`.
pub fn hex(rgb: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", rgb.r, rgb.g, rgb.b)
}

/// Reads `#rrggbb` or `rrggbb`.
pub fn parse_hex(text: &str) -> std::result::Result<Rgb, String> {
    let digits = text.strip_prefix('#').unwrap_or(text);
    let channel = |i: usize| {
        digits
            .get(i..i + 2)
            .and_then(|d| u8::from_str_radix(d, 16).ok())
    };
    match (digits.len(), channel(0), channel(2), channel(4)) {
        (6, Some(r), Some(g), Some(b)) => Ok(Rgb { r, g, b }),
        _ => Err(format!("`{text}` is not a colour like #1a2b3c")),
    }
}

/// The detected colour `rgb` names: the nearest, if near enough.
fn named(inventory: &ColourInventory, rgb: Rgb) -> Result<step_studio_domain::Oklab> {
    let distance = |other: Rgb| {
        let d = |a: u8, b: u8| f64::from(a) - f64::from(b);
        (d(rgb.r, other.r).powi(2) + d(rgb.g, other.g).powi(2) + d(rgb.b, other.b).powi(2)).sqrt()
    };
    inventory
        .colours
        .iter()
        .map(|c| (distance(c.display), c))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .filter(|(d, _)| *d <= SAME_COLOUR)
        .map(|(_, c)| c.colour)
        .ok_or_else(|| {
            let colours: Vec<String> = inventory.colours.iter().map(|c| hex(c.display)).collect();
            Error::InvalidInput(format!(
                "the art has no colour {}: its colours are {}",
                hex(rgb),
                colours.join(", ")
            ))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_colours_read_and_write() {
        let navy = Rgb {
            r: 0x1a,
            g: 0x2b,
            b: 0x6e,
        };
        assert_eq!(parse_hex("#1a2b6e"), Ok(navy));
        assert_eq!(parse_hex("1A2B6E"), Ok(navy));
        assert_eq!(hex(navy), "#1a2b6e");
        for bad in ["#1a2b6", "#1a2b6eff", "#gg0000", "", "#ééé"] {
            assert!(parse_hex(bad).is_err(), "{bad}");
        }
    }
}
