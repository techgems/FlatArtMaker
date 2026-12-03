//! The adapter: the shared fit loop, with visioncortex fitting each run.

use crate::vc_fit;
use step_studio_domain::settings::FitSettings;
use step_studio_domain::{CubicBezier, PxPoint, Result};
use step_studio_ports::CurveFitter;

/// Fits with visioncortex, splitting at corners first.
#[derive(Debug, Clone, Copy, Default)]
pub struct VisionCortexFitter;

impl CurveFitter for VisionCortexFitter {
    fn fit(&self, points: &[PxPoint], settings: &FitSettings) -> Result<Vec<CubicBezier>> {
        step_studio_fit_support::fit(points, settings, vc_fit::fit)
    }
}
