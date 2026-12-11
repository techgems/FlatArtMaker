//! [`AcrylicEngine`]: the JavaScript face of an
//! [`AcrylicProject`](crate::acrylic_project::AcrylicProject), in the same
//! style as [`Engine`](crate::Engine). STEP stays in `step-studio-wasm-step`,
//! which takes this engine's `vectorModel()`.

use crate::acrylic_project::AcrylicProject;
use crate::types::Slicer;
use crate::{JsResult, fail, from_js, to_js};
use wasm_bindgen::prelude::{JsValue, wasm_bindgen};

/// One open acrylic project. Keep one per project: its pipeline caches
/// every stage.
#[wasm_bindgen]
pub struct AcrylicEngine {
    project: AcrylicProject,
}

#[wasm_bindgen]
impl AcrylicEngine {
    #[wasm_bindgen(constructor)]
    pub fn new() -> JsResult<AcrylicEngine> {
        let project = AcrylicProject::new().map_err(fail)?;
        Ok(AcrylicEngine { project })
    }

    /// Starts over on an SVG file's bytes (`specs/acrylic-flat-to-paint.md`,
    /// "From an SVG"): default settings sized to 100 mm, no roles chosen.
    /// Throws for a gap in the lines. Builds nothing: with a `needsChoice`
    /// verdict the pre-screen asks first.
    #[wasm_bindgen(js_name = loadSvg, unchecked_return_type = "LoadedAcrylicSvg")]
    pub fn load_svg(&mut self, svg: &[u8]) -> JsResult<JsValue> {
        to_js(&self.project.load_svg(svg).map_err(fail)?)
    }

    /// The detected label map, one cell per source pixel: indices into the
    /// inventory's colours.
    #[wasm_bindgen(js_name = detectedLabels)]
    pub fn detected_labels(&mut self) -> JsResult<Vec<u16>> {
        self.project.detected_labels().map_err(fail)
    }

    /// The settings, the colour roles among them.
    #[wasm_bindgen(js_name = setSettings)]
    pub fn set_settings(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "AcrylicSettings")] settings: JsValue,
    ) -> JsResult<()> {
        self.project
            .set_settings(from_js(settings, "acrylic settings")?);
        Ok(())
    }

    /// The colours with their roles under the current settings, and the
    /// verdict: after new roles, whether the model can be built yet.
    /// Builds nothing.
    #[wasm_bindgen(unchecked_return_type = "ColourInventory")]
    pub fn inventory(&mut self) -> JsResult<JsValue> {
        to_js(&self.project.inventory().map_err(fail)?)
    }

    /// Builds the model and says what the user should know about it.
    #[wasm_bindgen(unchecked_return_type = "AcrylicReport")]
    pub fn report(&mut self) -> JsResult<JsValue> {
        to_js(&self.project.report().map_err(fail)?)
    }

    #[wasm_bindgen(js_name = vectorModel, unchecked_return_type = "VectorModel")]
    pub fn vector_model(&mut self) -> JsResult<JsValue> {
        to_js(&self.project.vector_model().map_err(fail)?)
    }

    #[wasm_bindgen(js_name = meshParts, unchecked_return_type = "MeshPartInfo[]")]
    pub fn mesh_parts(&mut self) -> JsResult<JsValue> {
        to_js(&self.project.mesh_parts().map_err(fail)?)
    }

    /// Part `part`'s vertices: x, y, z in mm, z up.
    #[wasm_bindgen(js_name = meshPositions)]
    pub fn mesh_positions(&mut self, part: usize) -> JsResult<Vec<f32>> {
        self.project.mesh_positions(part).map_err(fail)
    }

    /// Part `part`'s triangles: vertex-index triples.
    #[wasm_bindgen(js_name = meshIndices)]
    pub fn mesh_indices(&mut self, part: usize) -> JsResult<Vec<u32>> {
        self.project.mesh_indices(part).map_err(fail)
    }

    #[wasm_bindgen(js_name = export3mf)]
    pub fn export_3mf(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "Slicer")] slicer: JsValue,
        name: &str,
    ) -> JsResult<Vec<u8>> {
        let slicer: Slicer = from_js(slicer, "slicer")?;
        self.project.export_3mf(slicer, name).map_err(fail)
    }
}
