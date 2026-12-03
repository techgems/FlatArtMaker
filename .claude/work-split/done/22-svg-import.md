# 22: SVG import

**Completed:** 2026-11-18 · commit 1831559

**Depends on:** 16, 17, 18 · **Spec:** Later (v2 candidates), "importing an existing colour SVG"; Pipeline steps 3, 8 and 9

## Goal
Let a project start from a finished colour SVG as well as a raster image. The SVG's filled shapes become the shared-border map directly, so the raster stages are skipped: load, colour detection, clean-up, printability and tracing (Pipeline steps 1, 2, 4, 6 and 7). Everything else works as for an image: colour mapping and the editor, the previews, saved projects, and the 3MF, STEP and SVG downloads.

## Rule: only what's visible counts
Set by the user (2026-11-18). This is expected behaviour, not an error or a warning.
- **The model is what the SVG shows when rendered.** Anything hidden or covered is ignored:
  - shapes, or parts of shapes, covered by shapes painted later
  - anything clipped away
  - anything not displayed (`display="none"`, `visibility="hidden"`)
  - shapes with zero area
- **Ignored shapes leave no trace:**
  - no faces or borders
  - no colour, so they don't count toward the 16 limit
  - no effect on the art bounds

## Reference file
[`fixtures/dragonite/dragonite-colored.svg`](../../fixtures/dragonite/dragonite-colored.svg), from the user, shows what the SVGs are expected to be like. It's an Affinity Designer export. It's tracked in git, like the Jolteon fixture.
- **Layout: a tiling, not stacked shapes.**
  - **The outline:** one black compound path with 66 subpaths. It has no `fill`, so it's black by default.
  - **The colours:** one compound path per fill colour, 12 in all. Each sits exactly in the outline's holes.
  - **No visible overlaps:** rendered one at a time, no two shapes overlap, apart from anti-aliasing at the edges.
- **Shared borders are close, not identical.**
  - Every vertex of a colour shape lies within 0.001 units of an outline vertex, but only 24 of 1,052 match exactly.
  - The outline and the colours sit under different transforms, and coordinates are rounded to 3 decimals.
  - So the reader must snap near-matching borders into one shared border. Matching them exactly would leave slivers and gaps.
- **Hidden shapes.**
  - 10 red shapes are clipped to the outline, but they lie over the colour fills, so the clip hides them entirely. Chrome draws no red pixels.
  - Under **Rule: only what's visible counts**, they're ignored, so red doesn't become a colour. Clip paths must therefore be applied.
  - That leaves **13 visible colours**.
- **Other features used:**
  - fill rules set through inherited `style` (the root says `evenodd`; the outline overrides it with `nonzero`)
  - nested `matrix()` transforms
  - absolute `M`, `C`, `L` and `Z` path commands only
- **Not used:** strokes, text, gradients, opacity, images, `<use>`.
- **No physical size:** `width="100%"` and a 562 × 562 viewBox. The X/Y size control sets the size, as for images.

## Decisions (settled with the user, 2026-11-18)
1. **Spec:** written by Claude, in SPEC.md **SVG import** (plus the scope line, workspace layout and interface table).
2. **Architecture:** approved. Three ports:
   - **`ShapeReader`** (`step-studio-read-usvg`): bytes → `FilledShapes`, the filled shapes in paint order, in image space (longest side 1024 px).
   - **`ShapeFlattener`** (`step-studio-flatten-linesweeper`): `FilledShapes` → `VectorArt`, only the visible parts as a shared-border map labelled by fill. Faces thinner than 0.05 px join a neighbour.
   - **`VectorStages`** (`step-studio-vector`, in house): `rasterize` to a `Detection` for the colour editor, and `recolour` faces by the mapping and paints, merging neighbours of one colour.
   - **Pipeline:** a second input, an SVG, that replaces steps 1, 2, 4, 6 and 7.
   - **Mapping:** `MappingSettings` gains `fold_edge_tones` (off for SVGs).
3. **Libraries:** `usvg` and `linesweeper`. The user first approved `i_overlay`, then approved the switch: `i_overlay` loses which shape each edge came from, so a multi-colour tiling would need hand-written snap rounding. `linesweeper`'s `Topology` gives per-shape winding numbers on both sides of every edge. A prototype on Dragonite took 0.1 s and gave 13 colours, with the hidden red reduced to slivers at most 0.007 px wide.
4. **Curves:** kept exact through `linesweeper`; no refit.
5. **Content:** as in SPEC.md **SVG import**. Strokes are converted to fills.
6. **More than 16 fills:** merge by similarity, as for images.
7. **Loading:** the SVG code is in the main engine, not a separate module.
8. **Editor and settings:** as in SPEC.md **SVG import**. The source kind comes from the MIME type, so the project schema is unchanged.

## Deliverables
- **Engine:**
  - **The three ports**, each with a contract and a `testkit` conformance suite. For example:
    - faces cover the filled area exactly once
    - every border has two different sides
    - a shape fully covered by later shapes, or clipped away, leaves no face
    - neighbours whose borders differ by less than the tolerance share one border, with no sliver or gap
    - the same input gives the same output
  - **One adapter crate per port.** The third-party crate is private to it.
  - **The pipeline's SVG entry point:**
    - each distinct fill is a detected colour, and faces carry their colour through the mapping
    - mesh and exports are unchanged
    - the art bounds, and so the X/Y size, come from the bounding box of the visible shapes
  - **Wiring:**
    - WASM: `loadSvg(bytes)`, returning the same info as `loadImage`
    - CLI: `flatart in.svg out.3mf` picks the path by file extension
- **UI:**
  - **Upload:** accepts `.svg` (`image/svg+xml`). The upload notice says what an SVG may contain.
  - **Session:** opens an SVG through the engine, without the raster decoder.
  - **Previews:**
    - the Original tab shows the SVG
    - the Mapped colours tab and the editor canvas draw the faces
    - settings that don't apply are hidden
  - **Errors:** unsupported content gives a clear error naming what's wrong.
- **Saved projects:**
  - The SVG's bytes and MIME type are stored like an image.
  - The source kind is either derived from the MIME type (no schema change), or stored, with a schema bump and a migration. Decide which.
  - Project thumbnails work for SVG projects.

## Acceptance
- **Conformance and properties:**
  - Both adapters pass their conformance suites.
  - Property tests on random overlapping shapes: faces are closed, every border has two different sides, and the mesh is watertight.
- **Hidden content is ignored:** a test file has shapes that are fully covered, partly covered, clipped away, `display="none"` and `visibility="hidden"`. Only the visible parts become faces, and the hidden shapes' colours aren't counted.
- **Golden tests through the CLI** use three fixtures:
  - an SVG exported by the app from Jolteon
  - the reference file, Dragonite. It must give 13 output colours (no red) and no face narrower than the snap tolerance, so no slivers or gaps between the outline and the colours.
  - one hand-made SVG with groups, transforms, overlapping shapes and holes

  For each:
  - the 3MF opens in both slicers as separate parts on the right extruders, with no gaps and no repair warnings
  - the STEP opens in Fusion with one component per output colour
- **Round trip:** importing the app's own SVG export, then exporting it again, gives the same faces and colours.
- **Unsupported content:** text, a gradient and an embedded image each give their error, and nothing panics across the WASM boundary.
- **Vitest:**
  - opening an SVG skips the raster decoder
  - a saved SVG project reopens with its edits
- **Manual check in the browser:**
  - upload Dragonite, remap and recolour a colour, and paint a face
  - reload the page and reopen the project
  - download the 3MF and the STEP
- All Svelte files pass `svelte-autofixer`.

## Outcome (2026-11-18, not committed)
- **Done:** everything under **Deliverables**, per the decisions above. Details for the closing note:
  - Shapes are also clipped to the SVG's own area, since nothing outside it shows (added to the `ShapeReader` contract).
  - The flattener gives each distinct outline one tag in linesweeper, however many shapes or clips use it. Dragonite's red shapes all share one clip, and without this the copies piled up at every junction.
  - Curves shorter than the flatten tolerance are folded into a neighbour, so the mesh never sees a zero-length edge.
  - Dragonite: 13 fills, 66 faces, 0.1 s natively. In the browser, the workspace shows in 0.5 s and the 3D model in 0.2 s more.
  - The engine `.wasm` grew from 707,917 to 1,381,900 B (583,448 B gzip); see `NOTES.md`.
- **Checked:**
  - conformance suites for the three ports
  - CLI tests in `crates/step-studio-cli/tests/svg_import.rs`: Dragonite (golden), the app's own SVG export, overlaps with holes and transforms, hidden content, refused content
  - property tests in `crates/step-studio-cli/tests/svg_props.rs`: random overlapping rectangles, circles and rings with holes, rotated; the map's structure, watertight parts and the same file twice (32 cases per run; 1,000 passed once)
  - the WASM project gives the CLI's 3MF byte for byte
  - Vitest, including the real engine's contract for `loadSvg`
  - in the browser: upload Dragonite, paint an area, remap Grey to Black, confirm, reload, reopen with the edits, then produce the 3MF and STEP (captured in the page, not saved)
- **Not checked yet:**
  - the 3MF in PrusaSlicer and Bambu Studio, and the STEP in Fusion: the user's checks
