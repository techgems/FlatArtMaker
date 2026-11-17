# 22: SVG import

**Depends on:** 16, 17, 18 · **Spec:** Later (v2 candidates), "importing an existing colour SVG"; Pipeline steps 3, 8 and 9

## Goal
Let a project start from a finished colour SVG as well as a raster image. The SVG's filled shapes become the shared-border map directly, so the raster stages are skipped: load, colour detection, clean-up, printability and tracing (Pipeline steps 1, 2, 4, 6 and 7). Everything else works as for an image: colour mapping and the editor, the previews, saved projects, and the 3MF, STEP and SVG downloads.

## Decisions needed before starting
Settle each with the user first; none is in the spec yet.
1. **Spec change.**
   - SVG import is listed under **Later**. It needs its own section: what an SVG may contain, which edits and settings apply.
   - The scope line "Input: one raster image" changes too.
2. **Architecture change: new ports, domain types and pipeline flow.** Proposal:
   - **`ShapeReader`** port: `(&[u8]) -> Result<FilledShapes>`. Parses the file into filled shapes in paint order, with transforms applied, in SVG user units.
   - **`ShapeFlattener`** port: `(&FilledShapes, &FlattenSettings) -> Result<BorderMap>`.
     - Later shapes cover earlier ones; touching shapes of the same fill merge.
     - Builds junctions, borders and faces, with each border's curve shared by both sides.
   - **Domain:** `FilledShapes` (fill colour plus outline and holes as cubic Béziers), and the project's source kind (raster or SVG).
   - **Pipeline:** a second entry point (e.g. `set_vector_art`) that feeds the mapping, mesh and export stages; the raster stages don't run.
3. **New dependencies** (approval needed; survey them in `crate-survey.md`). Both must build for `wasm32-unknown-unknown` with no system libraries.
   - An SVG parser. Candidate: `usvg`, which resolves CSS, `<use>`, transforms and basic shapes into paths.
   - A boolean or overlay library for the overlaps. Candidates: `linesweeper` (keeps Béziers), `flo_curves` (keeps Béziers), `i_overlay` (polylines only).
4. **Exact curves or flattened.**
   - Exact Béziers through the overlay keep the STEP file's real curves.
   - Flattening to polylines first is simpler and more robust, but STEP then gets dense straight segments.
5. **What an SVG may contain.** Proposal:
   - **Supported:** solid fills on paths and basic shapes.
   - **Strokes:** convert them to filled outlines, or refuse the file. User's call.
   - **Refused, with a message naming the element:** text (no fonts in the worker; convert it to paths first), gradients, patterns, embedded images, masks, filters, clip paths and partial opacity.
6. **More than 16 fills:** treat each distinct fill as a detected colour and merge by similarity as now, or refuse the file.
7. **Which editor operations and settings apply.** Proposal:
   - **As now, on faces:** map, add, change, delete, base, reorder, reset, and the colour count.
   - **Paint region:** fills the face under the clicked point. Points are stored in SVG user units.
   - **Hidden for SVG projects:**
     - the eyedropper pin
     - the pixel settings: outside threshold, background colour, speckle area, upscale, and the thin-feature fix
   - **Thin-feature warning:** dropped, or computed on the vector model.

## Deliverables (once the decisions are settled)
- **Engine:**
  - **The two ports**, each with a contract and a `testkit` conformance suite. For example:
    - faces cover the filled area exactly once
    - every border has two different sides
    - a shape fully covered by later shapes leaves no face
    - the same input gives the same output
  - **One adapter crate per port.** The third-party crate is private to it.
  - **The pipeline's SVG entry point:**
    - each distinct fill is a detected colour, and faces carry their colour through the mapping
    - mesh and exports are unchanged
    - the art bounds, and so the X/Y size, come from the shapes' bounding box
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
- **Golden tests through the CLI** use two fixtures:
  - an SVG exported by the app from Jolteon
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
  - upload an SVG, remap and recolour a colour, and paint a face
  - reload the page and reopen the project
  - download the 3MF and the STEP
- All Svelte files pass `svelte-autofixer`.
