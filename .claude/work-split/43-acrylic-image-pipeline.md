# 43: Acrylic: image pipeline, traced-art SVG and wiring

**Scope:** acrylic applet · **Depends on:** 41, 42, 34, 36 · **Spec:** [`specs/acrylic-flat-to-paint.md`](../../specs/acrylic-flat-to-paint.md) ("From an image", "Outputs", "Saved projects")

## Goal
Make a black-and-white **image** an input to the acrylic engine: load → threshold → thicken → clean up → trace → the same two-label model and exports as an SVG, plus the **SVG download** only an image project has (the traced art, black on white).

## Pipeline (image path)
1. **Load** (`step-studio-raster`'s `load`): alpha → outside, art bounds.
2. **Threshold** (task 41) → two-label map.
3. **Thicken thin lines** (task 42), if on.
4. **Clean up:** the kept speckle merging, applied as task 40 decided.
5. **Printability upscale** and **trace**: `BorderTracer` (`step-studio-trace-graph`) with a `CurveFitter` (`step-studio-fit-kurbo`, the default; `step-studio-fit-visioncortex` stays a swap-in) turns the label map into the shared-border map, with the same curves and shared borders as flat art had.
6. From here on, **the SVG path's stages**: mesh, 3MF, STEP. The two paths meet at the two-label shared-border map and share everything after it.
- Each stage caches; changing the threshold re-runs from step 2, thickening from step 3, heights and fill holes from the mesh.

## Deliverables
- **Pipeline:** the image entry point on the acrylic pipeline (task 36), with the two paths meeting at the shared-border map. Only wiring crates name adapters.
- **Traced-art SVG exporter:** an `Exporter<VectorModel>` for the traced art, **black on white**, one `<path>` per face from the same Béziers (the existing `step-studio-svg` adapter may serve with a fixed two-colour palette; if it needs a contract change, stop and flag). This is also the **Vector (SVG)** preview. An SVG project offers none.
- **CLI:** the acrylic command also takes PNG (`step-studio-cli/src/png_image.rs`, kept for this), with `--threshold`, `--thicken`/`--no-thicken` and `--min-line-width`, and writes the SVG too.
- **WASM:** `loadImage(bytes)` on the acrylic engine class (the browser decodes with `decode-image.ts` and passes pixels, as the old flat-art flow did), `setSettings` with threshold and thickening, and `exportSvg`. Generated types only.
- **Goldens:** the task 41 fixture and one real hand-drawn scan from the user if they supply one: 3MF (both slicers), STEP and SVG pinned.
- **Size:** WASM size before and after, in [`NOTES.md`](NOTES.md).

## Acceptance
- `cargo test --workspace`, clippy and fmt pass; `cargo tree -p step-studio-wasm` now lists the tracer and fitter again (this is the expected, spec'd reversal of task 26's removal for the acrylic engine only).
- A threshold or thickening change re-runs only the stages after it (stage-run counts in a test).
- The same line drawing as an image (traced here) and as a hand-made SVG produce models whose base and line heights and part names are identical in structure.
- CLI and browser engine give identical bytes for the same image and settings.
- The SVG project's outputs and flat art's goldens are byte-identical to before.
