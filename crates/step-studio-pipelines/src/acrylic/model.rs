//! The acrylic model the exporters take (`specs/acrylic-flat-to-paint.md`,
//! "Output model"): flat art's [`VectorModel`] with the two fixed colours.
//!
//! The base runs from 0 to B under the whole art and is always there. Only
//! the lines rise, from B to B + C: base-coloured faces get no layer of
//! their own, their top is the base's top face, painted by hand.

use step_studio_domain::settings::{Extrusion, MeshSettings};
use step_studio_domain::{AcrylicSettings, BorderMap, Role, VectorModel};

/// The recoloured `borders` (from [`super::colours::recolour`]) sized and
/// extruded by `settings`.
pub fn vector_model(borders: BorderMap, settings: &AcrylicSettings) -> VectorModel {
    VectorModel {
        borders,
        palette: Role::palette(),
        scale: settings.scale,
        extrusion: Extrusion {
            colour: settings.line_height,
            base: Some(settings.base_height.layer_height()),
            fill_base_holes: settings.fill_base_holes,
            base_colour_layer: false,
        },
    }
}

/// The mesh builder's settings, for the 3MF and the 3D preview.
pub fn mesh_settings(settings: &AcrylicSettings) -> MeshSettings {
    MeshSettings {
        curve_tolerance: settings.curve_tolerance,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use step_studio_domain::MmPerPx;
    use step_studio_domain::settings::PrintScale;

    #[test]
    fn the_base_is_always_there_and_only_the_lines_rise() {
        let mut settings = AcrylicSettings::with_defaults(PrintScale::new(MmPerPx(0.1)).unwrap());
        settings.fill_base_holes = false;
        let model = vector_model(BorderMap::default(), &settings);
        assert_eq!(model.palette, Role::palette());
        assert_eq!(model.scale, settings.scale);
        let e = model.extrusion;
        assert_eq!(e.colour, settings.line_height);
        assert_eq!(e.base, Some(settings.base_height.layer_height()));
        assert!(!e.fill_base_holes);
        assert!(!e.base_colour_layer);
        assert_eq!(
            mesh_settings(&settings).curve_tolerance,
            settings.curve_tolerance
        );
    }
}
