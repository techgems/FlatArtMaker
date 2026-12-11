# 36: Acrylic: pipeline, CLI and WASM engine

**Scope:** acrylic applet · **Depends on:** 33, 34, 46, 47 · **Spec:** [`specs/acrylic-flat-to-paint.md`](../../specs/acrylic-flat-to-paint.md) ("From an SVG", "Outputs", "Saved projects")

## Goal
Chain the stages of tasks 33–35 into an acrylic **pipeline** that caches each stage, and expose it through the two wiring crates: the CLI and the browser engine. Only wiring crates name concrete adapters.

## Pipeline (SVG path)
read → flatten (flat art's adapters) → detect colours (flat art's step 3) → classify them into `Lines` / `Base` by the user's roles or the engine's rule (task 33) → refuse gaps in enclosing lines (task 47) → mesh → exports. Each stage caches its result; a change re-runs only the stages after it:
- changing the colour roles re-runs from the classify stage (read, flatten and detection are cached)
- changing B, C, scale, curve tolerance or "Fill holes in base" re-runs the mesh and exports, never the read, flatten or classify
- there is no colour-mapping step, no edit log and no undo

## Deliverables
- **`step-studio-pipelines`:** `AcrylicPipeline`, in the crate's own `acrylic` module beside flat art's `FlatArtPipeline` (task 46 renames the crate and that type). It is built through its own builder from `Box<dyn Trait>` and depends only on domain and ports.
  - **One pipeline type per applet, named for it.** Never a mode flag on another applet's pipeline: the two flows diverge right after flattening, so a shared type would be mostly branching.
  - **Share mechanism, not flow:** the stage cache and the thumbnail builder are the crate's, shared by every applet. The stage list is the applet's own.
- **CLI (`step-studio-cli`):** an acrylic command that takes an SVG and writes a 3MF (`--slicer prusa|bambu`) or STEP, with flags for B, C, size and fill holes. **Colours:** the CLI can't ask, so with more than two colours it uses the engine's suggestions and prints the colour warning with each colour's role; `--lines <hex>` and `--base <hex>` (repeatable) set roles explicitly, and `--roles-from-suggestion` isn't needed because that is the default. A PNG is refused with a clear message (it becomes valid in task 43).
- **WASM (`step-studio-wasm`):** an acrylic engine class beside `Engine`, same style (values through serde, typed arrays for buffers, every error a thrown `Error`, no panics): `loadSvg` (returns the colour inventory and verdict, task 33; builds nothing yet if the verdict is `NeedsChoice`), `detectedLabels` (the detected label map, for the pre-screen's picture), `setSettings` (including the colour roles), `report` (sizes, parts, and the colour warning), `meshParts`, `meshPositions`, `meshIndices`, `export3mf`, `exportStep` (STEP stays in `step-studio-wasm-step`, as for flat art). Generated TypeScript types, never hand-copied.
- **Goldens:** the CLI builds every `fixtures/acrylic/` SVG to 3MF (both slicers) and STEP; bytes pinned, as flat art's goldens are.
- **Size:** the WASM size before and after, in [`NOTES.md`](NOTES.md)'s table.

## Acceptance
- `cargo test --workspace`, clippy and `cargo fmt --all --check` pass.
- `cargo tree -p step-studio-cli` and `-p step-studio-wasm` show the acrylic adapters; `cargo tree -p step-studio-pipelines` shows no adapter crate.
- A test shows the caching rules above (counting stage runs).
- CLI and browser engine give identical 3MF bytes for the same fixture and settings (checked the way task 14 did).
- Flat art's CLI output and goldens are byte-identical to before.
