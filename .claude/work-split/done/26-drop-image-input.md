# 26: Drop image input (SVG only)

**Completed:** 2026-12-03 · commit 30e88c6

**Depends on:** 25 · **Spec:** [`SPEC.md`](../../../SPEC.md), [`specs/flat-art.md`](../../../specs/flat-art.md), [`specs/acrylic-flat-to-paint.md`](../../../specs/acrylic-flat-to-paint.md)

## Goal
The flat-art applet takes **SVG uploads only**. Raster images (PNG, JPG, WebP) and the colour vectoriser behind them leave the app: the in-app tracing quality is low, and better external vectorisers exist. Set by the user, 2026-11-28.

This one task holds **all** of it: the spec change and every code, test, fixture and doc change. Nothing of it lands elsewhere.

**Keep what brightness tracing can reuse.** The acrylic applet ([`specs/acrylic-flat-to-paint.md`](../../../specs/acrylic-flat-to-paint.md), "From an image") may still trace black-and-white images by a brightness threshold. Code that serves that path stays in the workspace, compiled and tested, even when no wiring uses it. What goes is the **colour** vectoriser: colour detection, edge-tone handling, colour clean-up and the image flow around them.

## Why after 25
Task 25 changes the same code: `step-studio-mapping`, the output-colour ID scheme, the colour editor and the goldens. Doing this first would make 25 rework moved code. The uncommitted flattening work in the tree (`step-studio-flatten-linesweeper`, the `ShapeFlattener` port and testkit) belongs to 25.

## Keep or remove
The classification below was reviewed and confirmed by the user, 2026-11-28. If the code shows an item doesn't fit its row, ask before deviating.

### Kept for brightness tracing (stays in the workspace, out of flat-art's wiring)
| Code | What the acrylic image path uses it for |
|---|---|
| `step-studio-raster`: `load` | alpha → outside, art bounds (acrylic "From an image": Outside) |
| `step-studio-raster`: `grid` | neighbours and connected areas for every pixel stage |
| `step-studio-raster`: `printability` (upscale) and `thin` (the morphological opening) | the basis of "Thicken thin lines" |
| `step-studio-raster`: speckle merging (`merge_speckles`) | removes specks a threshold leaves in scans |
| `step-studio-raster`: `paint` | also used by the SVG path (the editor's label map); stays wired |
| `step-studio-trace-graph` (`BorderTracer`) | label map → shared-border map (Pipeline step 7) |
| `step-studio-fit-kurbo`, `step-studio-fit-visioncortex`, `step-studio-fit-support` (`CurveFitter`) | curve fitting inside tracing |
| Ports `BorderTracer`, `CurveFitter`, `RasterStages` and their testkits | the contracts those crates keep passing |
| Domain: `LabelMap`, `LoadSettings`, `PrintabilitySettings`, `TraceSettings`, `FitSettings`, `MinFeatureWidth`, `ThinFeature`, `Printable`, `LoadedImage`, `ArtBounds` | the types the kept stages take and return |
| CLI: the PNG reader (`step-studio-cli/src/png_image.rs`, its `png` dependency) and its tests | PNG input for the acrylic CLI path |
| Web: image decoding (`engine/utils/decode-image.ts`) and its tests | PNG, JPG and WebP input for the acrylic UI |

- **`RasterStages`:** flat-art keeps calling only `paint`. If `clean_up` loses the mode filter (below), its contract and testkit change to match. Don't split or rename the port in this task; flag it if that looks necessary.
- **Kept crates stay workspace members,** so `cargo test --workspace` and clippy keep covering them. Each kept crate's `lib.rs` doc says it's kept for the acrylic applet's brightness tracing and that no wiring uses it yet.
- **PNG input stays in the code, not in the app** (set by the user, 2026-11-28). The PNG reader and the browser image decoding remain, with their tests, so the acrylic applet reuses them instead of restoring them from history. Flat art no longer calls them: the CLI's flat-art command and the upload refuse images. Each module's doc comment says why it's kept. If keeping one unused trips a lint (dead code, unused export), make it reachable from its tests or expose it through the module's public surface; don't silence the lint.

### Removed (colour vectoriser and image flow)
| Code | Notes |
|---|---|
| `flatart-quant-kmeans` (whole crate), the `ColorQuantizer` port and its testkit, `QuantSettings` | k-means colour detection. Drop the `palette` workspace dependency if nothing else uses it. |
| Edge tones in `step-studio-mapping` (`auto.rs`) and in `SimilarityTree` | an SVG never has edge tones (SPEC "SVG import", step 4) |
| Eyedropper pins: the pin edit operation, `pins` in detection, the editor's "Pin a missed colour" | image-only |
| The mode filter in `step-studio-raster::clean_up` | removes the in-between colours of anti-aliased colour edges; a threshold leaves none |
| The image stages in `step-studio-pipeline` (load, detect, clean up, printability, trace), `set_image`, `loaded()` and the thin-feature results | the pipeline becomes the SVG graph only |
| The vectorisation settings (see **Vectorisation settings** below) | bump the settings version; old saved settings still load (unknown fields ignored or migrated, never an error) |
| Rematching detected colours after an Advanced setting changes detection (`step-studio-mapping/rematch.rs`) | remove only if nothing in the SVG path still needs it; decide by the tests |
| Wiring: every removed or kept-but-unwired adapter leaves `step-studio-cli` and `step-studio-wasm` | only wiring crates change for this |
| CLI: image input to the flat-art command, and the vectorisation flags | the command takes an SVG; the PNG reader itself is kept (above) |
| Web: the image upload flow (the image branch of `session`, image types in `upload/utils/accepted.ts`), the vectorisation controls, the editor's original-image toggle and pin action, the thin-feature warnings, the Mapped colours and Vector (SVG) tabs | only SVG flows remain; the image decoding itself is kept (above) |
| Goldens and fixtures for images: the Jolteon goldens and `edits.json`; `jolteon.png` and its `.gitignore` exception unless a kept crate's tests use it | Dragonite, Charmander and Gyarados stay |

### Vectorisation settings
Set by the user, 2026-11-28: the settings that only control colour vectorising go, everywhere: the flat-art `Settings`/`Advanced` domain types, the CLI flags, the web controls and their tests, and the spec's control tables.

| Setting | Where it is today |
|---|---|
| Detected colours (max) | Advanced |
| Speckle area | Advanced |
| Trace upscale | Advanced |
| Smoothing tolerance | Advanced |
| Corner threshold | Advanced |
| Fix thin features, thin-feature threshold | Printability group (the whole group goes) |
| Outside threshold, background colour | Load (Pipeline step 1) |

- **What's left:** the primary sliders (C and B), the X/Y size, and in Advanced: Output colours, Curve tolerance (mesh only) and Fill holes in base.
- **The domain types stay** where the kept stages use them (`TraceSettings`, `FitSettings`, `PrintabilitySettings`, `LoadSettings`, `MinFeatureWidth`); only flat-art's `Settings` stops holding them.
- **Old saved projects** that carry these values still open; the values are dropped on load.

### Record what's gone
In [`NOTES.md`](../NOTES.md), a short "Removed in task 26" entry naming what was removed (the k-means crate, the mode filter, edge tones, pins, the vectorisation settings), with the commit to find them in.

## Spec change
Draft it first, show the user the wording, and write it only once approved (index rule: specs are never edited silently). It covers:
- **Master spec ([`SPEC.md`](../../../SPEC.md)):** the Applets row ("a flat-colour image or SVG" → SVG); the Playwright smoke test ("load an image" → "load an SVG"); **Not decided yet → Shared crates** notes that the tracing, fitting and pixel crates are kept for the acrylic applet.
- **Flat-art spec:**
  - Scope: input is one colour SVG; "Supported art" and the colour-count text lose everything about images, edge smoothing and edge tones.
  - Crates, Engine layout and Interfaces: remove `ColorQuantizer` and `flatart-quant-kmeans`; move `BorderTracer`, `CurveFitter`, `RasterStages` (except `paint`) and their crates to the acrylic spec (or a shared section), and the image-decoding row with them.
  - Pipeline: the SVG import pipeline becomes **the** pipeline. Steps 1, 2, 4, 6 and 7 go, along with pins, edge tones, the detection-rematch rule and the thin-feature fix. The shared-border map, mapping, painting, the edit log, mesh and exports stay.
  - UI: the Printability group and the vectorisation rows of the Advanced table go (see **Vectorisation settings**), as does the "Hidden" list in SVG import; the note before upload points to Affinity and Inkscape for vectorising an image (see **Decisions** 2); tabs **Original** and **3D**; the editor loses the original-image toggle, the pin action, the edge-tone wording and the thin-feature warning.
  - Saved projects: what happens to image projects saved earlier (see **Decisions**).
  - Milestones: history stays; add a dated line saying image input was dropped, and why.
- **Acrylic spec:** it now cites flat-art Pipeline steps 1, 6 and 7 and the thin-feature fix, which this change deletes. Move those descriptions (outside and art bounds, upscaling and the morphological opening, border tracing) into the acrylic spec, so it doesn't point at removed sections. Its behaviour doesn't change.

## Decisions (confirmed by the user, 2026-11-28)
1. **Image projects already saved in browsers:** they stay in **Recent projects**, marked as no longer supported. Opening one says so and offers to download the original file; delete works as usual. Nothing is deleted automatically.
2. **Upload copy:** the start screen says the app takes a colour SVG and points users who have an image to vectorise it first in:
   - **Affinity** (now free): **Vector → Image Trace**, the best tracer the user has used. Name it first.
   - **Inkscape:** **Path → Trace Bitmap**.
   - Check both menu paths against current versions before writing the copy; if a path differs, ask.
3. **Task 24 (preview tabs per source):** superseded. This task shows only **Original** and **3D**, opening on **3D**, for every project. Close 24 as superseded: move it to `done/` with `**Superseded by:** task 26` under its title, and in `00-index.md` tick it, point its link at `done/` and put "superseded by 26" in its **Completed** cell.
4. **Task 23 (SEO, open):** its copy lists PNG, JPG and WebP inputs. Update that task file's wording to SVG only, here.

## Decisions (confirmed by the user, 2026-12-03)
5. **Output colours applies to SVGs.** A new project has no count set: the count is the number of detected colours, so nothing merges. The user lowers it to merge the most similar colours (by the `SimilarityTree`) and raises it again, up to the number of detected colours. The editor's **Colour count** and its merge preview stay, for every project. Saved SVG projects load with the count not set (their saved count was never applied).
6. **The eyedropper goes everywhere:** pins, Add colour and a chip's colour details. It sampled the original raster image. `colour-mapping/utils/image-sampler.ts` goes with it.
7. **`SimilarityTree` stays** (only edge tones leave it): it drives the colour count's merges.
8. **The acrylic spec is out of scope.** This task changes only flat art (plus the master spec rows that describe it). The acrylic spec is not edited, even where it cites removed flat-art sections; the user will refine it separately, starting with hand-made SVGs. The acceptance line about the acrylic spec is waived.

## Deliverables
- The approved spec change, written.
- Every removal in **Removed**, with the code, tests, docs (crate docs, [`README.md`](../../../README.md), `00-index.md` intro if needed) and comments citing removed SPEC sections updated.
- Every item in **Kept** still builds and passes its own unit and conformance tests, with no consumer.
- No port or domain type changes beyond the removals listed. Any other change to a kept port's signature: stop and flag.
- The WASM size before and after, in [`NOTES.md`](../NOTES.md)'s size table.
- Svelte and TypeScript rules from `.claude/CLAUDE.md` (skills, autofixer) for every web file touched.

## Acceptance
- `./ci.ps1` passes.
- `cargo tree -p step-studio-wasm` and `cargo tree -p step-studio-cli` list none of `flatart-quant-kmeans`, `step-studio-trace-graph`, `step-studio-fit-*`; `flatart-quant-kmeans` no longer exists.
- `cargo test -p step-studio-raster -p step-studio-trace-graph -p step-studio-fit-kurbo -p step-studio-fit-visioncortex -p step-studio-fit-support` passes, including the conformance suites.
- The CLI builds Dragonite, Charmander and Gyarados (3MF, STEP, SVG) with the same output as before this task, and rejects a PNG with a clear message. `flatart --help` lists no vectorisation flag.
- The PNG reader's and the image decoder's own tests still run and pass.
- In the built-in browser, with the dev server:
  - the upload accepts only SVG and refuses a PNG with a clear message
  - Dragonite opens with tabs **Original** and **3D**; the colour editor, the colour count and painting work; all three downloads work
  - no vectorisation control, image-only tab or editor action is shown; Advanced holds only Output colours, Curve tolerance and Fill holes in base
  - a saved image project behaves as decided in **Decisions** 1
  - a saved SVG project from before this task reopens with the same colours and settings
  - no console errors
- No spec text still describes image input for flat art, and the acrylic spec cites no removed section.
