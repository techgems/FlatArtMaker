# 36: Acrylic: pipeline, CLI and WASM engine

**Completed:** 2026-12-11 · commit ca7bb81

**Scope:** acrylic applet · **Depends on:** 33, 34, 46, 47 · **Spec:** [`specs/acrylic-flat-to-paint.md`](../../../specs/acrylic-flat-to-paint.md) ("From an SVG", "Outputs", "Saved projects")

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
- **Size:** the WASM size before and after, in [`NOTES.md`](../NOTES.md)'s table.

## Acceptance
- `cargo test --workspace`, clippy and `cargo fmt --all --check` pass.
- `cargo tree -p step-studio-cli` and `-p step-studio-wasm` show the acrylic adapters; `cargo tree -p step-studio-pipelines` shows no adapter crate.
- A test shows the caching rules above (counting stage runs).
- CLI and browser engine give identical 3MF bytes for the same fixture and settings (checked the way task 14 did).
- Flat art's CLI output and goldens are byte-identical to before.

## Outcome
- **Pipeline:** `step-studio-pipelines/src/acrylic/{builder,pipeline}.rs`. Stages: read → flatten → detect → gaps (both rules, keyed on the detection only) → classify (detection + roles) → recolour (gated by the gap check) → mesh (borders + scale, heights, holes, tolerance) → export. It shares flat art's `Cache` and thumbnail renderer; the thumbnail is black lines on white. No domain type changed: gaps and classify report under the existing `Stage::DetectColours` and `Stage::MapColours`.
- **Caching test:** `acrylic/tests.rs` counts each fake adapter's runs: each stage runs once until its inputs change; new roles re-run recolour and mesh only (a role equal to the suggestion re-runs nothing); B, C, size, tolerance and holes re-run only the mesh; a gap refuses the model but not the colours.
- **CLI:** `step-studio-cli acrylic <in.svg> <out.3mf|.step> [--slicer prusa|bambu] [--base-height 3.4] [--line-height 1.0] [--size-x 100] [--no-fill-holes] [--lines <hex>]… [--base <hex>]… [-q]`. The output's extension picks 3MF or STEP. Flat art's usage, with no subcommand, is unchanged. A `--lines`/`--base` colour names the nearest detected colour within 24 sRGB units, otherwise it is refused with the art's colours listed. Art that isn't black and white prints the colour warning, one line per colour with its role. A PNG, a gap, no colour as lines, a 3MF without `--slicer` and any other extension are refused, each saying why. `AcrylicJob` (`src/acrylic_job.rs`) is the library form, used by the tests.
- **Goldens:** `crates/step-studio-cli/tests/acrylic_cli.rs` covers every `fixtures/acrylic` SVG (25: 15 build, 10 refused with their reason) in `fixtures/acrylic/expected/`, replacing task 34's five. The binary's bytes equal the library's for both slicers and STEP. Flat art's goldens are unchanged.
- **WASM:** `AcrylicEngine` (`acrylic_engine.rs`) wraps `AcrylicProject` (`acrylic_project.rs`), with `loadSvg`, `detectedLabels`, `setSettings`, `report`, `vectorModel`, `meshParts`, `meshPositions`, `meshIndices` and `export3mf`; TypeScript is generated (`LoadedAcrylicSvg`, `AcrylicReport`, `AcrylicSettings`, `ColourInventory`). `loadSvg` refuses a gap and builds nothing. STEP stays in `step-studio-wasm-step`, whose `exportStep` takes this engine's `vectorModel()` unchanged. Flat art's mesh buffers moved to `mesh_buffers.rs`, shared by both engines.
- **CLI = browser:** `acrylic_tests.rs` checks every fixture: the same 3MF bytes for both slicers, or the same refusal; and the same `VectorModel` (so the same STEP) for three fixtures.
- **`cargo tree`:** cli and wasm list the acrylic adapters (gaps, mesh, 3MF, usvg, linesweeper, vector, i_triangle; cli also step-truck); pipelines lists only domain and ports.
- **Size:** `.wasm` 1,285,008 → 1,348,219 B, gzip 544,828 → 567,493 B (+22,665 B), in [`NOTES.md`](../NOTES.md).
- **Left as is:** task 34's `examples/acrylic_export.rs` overlaps with the CLI command now; it still works.
