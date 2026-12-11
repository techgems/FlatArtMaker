use crate::Triangulator;
use step_studio_domain::settings::MeshSettings;
use step_studio_domain::{MeshModel, Result, VectorModel};

/// Builds the printable parts from the vector model (Pipeline step 6).
///
/// B is `model.extrusion.base` (`None` for no base) and C is
/// `model.extrusion.colour`.
///
/// # Contract
/// - **Flattened once:** each border becomes one polyline, within
///   `settings.curve_tolerance` of its curve, ending exactly at the border's
///   ends. Every part uses those same points, so parts that meet along a
///   border share identical edge points. No two flattened stretches cross,
///   even where their curves are closer than the tolerance.
/// - **Placement:** millimetres, x right and y up (the image's y flipped).
///   The outline's lowest x and y are 0, so the footprint is the art's
///   extent in source pixels times `model.scale`.
/// - **With a base:** the first part is the `Base`, in the palette's base
///   colour. It covers every face from z = 0 to B and nothing higher: the
///   base colour's faces are never merged into it. With `fill_base_holes`,
///   outside areas enclosed by the art are filled from 0 to B too.
/// - **Colour parts:** one per output colour that has faces, in palette
///   order, the base colour included. Each runs from B to B + C, or from 0
///   to C with no base.
/// - **No base colour layer:** with a base and
///   `model.extrusion.base_colour_layer` off, the base colour has no colour
///   part: its faces are only base. Everything else is as above. With no
///   base the setting is ignored.
/// - **Watertight:** every part's mesh is closed and faces outward, as
///   `testkit::mesh::assert_watertight` checks.
/// - **Triangulation** goes only through `triangulator`.
/// - **Deterministic.**
pub trait MeshBuilder {
    fn build(
        &self,
        model: &VectorModel,
        settings: &MeshSettings,
        triangulator: &dyn Triangulator,
    ) -> Result<MeshModel>;
}
