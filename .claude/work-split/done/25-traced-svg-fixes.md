# 25: Bug fixes for traced SVGs

**Completed:** 2026-11-30 · commit 740d578

**Depends on:** 22 · **Spec:** [`specs/flat-art.md`](../../../specs/flat-art.md): Scope (Colour count), Pipeline step 3 (map colours, stable IDs), Pipeline step 8 (mesh), SVG import (Pipeline 3–4), UI (colour-mapping editor, Advanced)

## Goal
Two SVGs that the user exported from Affinity, after auto-tracing, don't give a usable preview or 3MF:
- **Charmander** (`Machida - Tokyo - Charmander.svg`) doesn't build at all.
- **Gyarados** (`Otsu - Shiga - Gyarados.svg`) builds, but it spends all 16 filaments on near-duplicate shades.

Both must open, preview and export with one output colour per real colour, and the 3MF must load cleanly in PrusaSlicer.

**The files are imperfect on purpose.** The user didn't clean up the tracing, so the app learns to handle files like these; the fix is in the app, never in the files.

The files are in `C:\Users\Carlos\Desktop\Card Shows and Merch\Pokelids\Vectors\Done in 3D\`. Both are 2344 × 2344 with a single `<g>` of solid-fill paths: 101 in Charmander, one with the default black fill, and 133 in Gyarados.

## Findings (2026-11-28, commit 7e12e07)
Reproduced with the CLI: `flatart --slicer prusa <file>.svg out.3mf --svg out.svg`.

### 1. Charmander: the mesh stage fails
- The CLI stops with `invalid input: a ring needs at least 3 points, got 2`. The error is raised in [`step-studio-tri-itriangle/src/triangulator.rs`](../../../crates/step-studio-tri-itriangle/src/triangulator.rs), so the web app gets no 3D preview and no 3MF either.
- The earlier stages pass. `cargo run --release -p step-studio-cli --example svg_check -- <file>` reports flatten with 67 fills, 101 faces, 104 borders and 2 junctions, then recolour with 95 faces and 98 borders.
- **Likely cause, to be confirmed:** a thin, lens-shaped face bounded by two curves between the same two points.
  - Flattening its curves at the mesh's curve tolerance (0.02 mm, `AdvancedSettings::curve_tolerance`) can reduce each curve to its chord, which leaves a ring of 2 points.
  - The sliver rule only removes faces thinner than 0.05 px, about 0.005 mm at a 100 mm print, so a face between about 0.005 and 0.04 mm thick reaches the mesh.
  - Find the face and confirm the cause before fixing it. It may also disappear once near-identical fills merge (finding 2), but fix it at its cause anyway: a file with genuinely different colours can produce the same face.

### 2. Gyarados: near-duplicate fills each take a filament
- The 3MF is geometrically sound. All 17 volumes are closed (every edge is shared by exactly 2 triangles), and their extents and heights are right. The exported SVG matches the original.
- **The colour list is wrong.** There are 16 filaments, and 7 of them are tiny near-duplicates: `Black2` (2.4 mm²), `Black3` (2.0 mm²), `SkyBlue2`, `SkyBlue3` (7.9 mm²), `Cream2` (8.7 mm²), `DarkRed2` (2.6 mm²) and `LightGrey2` (0.3 mm²). The real colours number 9.
- **Cause:** the tracer left every real colour as a family of slightly different fills, often in separate areas; for example the light blue appears as 12 fills between `#85b9db` and `#88bee0`.
  - Gyarados has 63 distinct fills and Charmander 67.
  - The old spec made each distinct fill a detected colour, with the count capped at 16. Merging by similarity stopped at 16, which split families instead of merging them, so separate areas of one colour became different colours.
- Charmander has the same problem once finding 1 is fixed.

### Fill clustering (scratch analysis, 2026-11-28)
Single-linkage merging of the distinct fills by ΔE (100 × OKLab distance, as `step-studio-mapping` uses):

| File | Fills | ≤ 3 ΔE | ≤ 5 ΔE | ≤ 8 ΔE |
|---|---|---|---|---|
| Gyarados | 63 | 9 | **9** | 8 |
| Charmander | 67 | 15 | **14** | 11 |
| Dragonite (`dragonite-colored.svg`) | 13 | 13 | **13** | 13 |

- The widest family spans 4.5 ΔE, among near-blacks: OKLab's cube root spreads the darkest tones, so `#000000` and `#020101` are 7 ΔE apart but look the same.
- 5 ΔE turned out wrong for Charmander: it kept its pure black (`#000000`, the default fill) apart from the traced blacks, and merged two different greens (`#616c3b` and `#496f4f`, 3.5 ΔE apart).
- With the image detector's near-black rule first (red, green and blue all ≤ `0x20` count as black), any threshold from 1.5 to 3 ΔE gives Gyarados 9, Charmander 14 and Dragonite 13. The spec uses 2.5 ΔE.

### Cause of finding 1 (confirmed)
Charmander's green face had a lobe of no area pinched off at two junctions 0.001 px apart, between near-identical curves (borders 2 and 3). The sliver rule measured the whole face, which was wide, so the lobe stayed. Recolour then split it out as a 2-border ring, which flattened to 2 points.

## Spec changes (approved by the user, 2026-11-28; in `specs/flat-art.md`)
- **SVG import, step 3:** near blacks count as black; then fills within 2.5 ΔE of each other, directly or through a chain, are one detected colour, by colour alone (they don't need to touch). Its colour is the area-weighted mean of its fills.
- **SVG import, step 4:** detected colours and output colours are one and the same: each detected colour is its own output colour, with no colour count, no merging by similarity and no limit. Merging by hand still works.
- **Images are unchanged:** their colour count, automatic merge and 16-colour limit stay (image input is to be dropped; task 26).
- **One colour, wherever it appears:** separate areas of the same colour are one output colour, one filament slot and one part.
- **Stable IDs:** automatic and added output colours use separate ID ranges, whatever the count. Projects saved under the old scheme (automatic 0–15, added from 16) still open with the same colours.

## Done
- **Finding 1:** the flattener's sliver rule also measures each part of a face pinched off at a vertex (`step-studio-flatten-linesweeper/src/graph.rs`). The `ShapeFlattener` contract and testkit check it too; the check fails on the old flattener.
- **Grouping:** `step-studio-vector/src/groups.rs`; rasterize and recolour use it. The `VectorStages` contract says so, with `SAME_COLOUR_MAX` (2.5) in `step-studio-ports`.
- **Detected = output for SVGs:** the pipeline sets an SVG's mapping target to its detected colour count; the wiring crates no longer set a count for SVGs.
- **No engine limit:** `MAX_OUTPUT_COLOURS` and `TooManyOutputColours` are gone, `OutputColourTarget` runs to 0x7fff, `Slot` is `u16`, and `OutputColourId::FIRST_ADDED` is 0x8000. The image limit of 16 is kept in the UI (Advanced range, editor count, add buttons, warning).
- **Saved projects:** schema version 2; migration `projects/utils/move-added-ids.ts` moves added IDs from 16 to 0x8000. `fixtures/jolteon/edits.json` uses the new IDs.
- **Web:** for an SVG, the editor's "Colour count" and the Advanced "Output colours" are hidden, and the counter, **+** and "+ New colour" have no limit.
- **Tests:** both files build 3MF and STEP with closed volumes, 9 and 14 colours, one black, no two colours within 2.5 ΔE (goldens in `fixtures/{charmander,gyarados}/expected/`); 20 colours end to end with the count setting ignored; separate same-colour areas as one colour and part; near blacks, chains and the two greens in unit tests; the v1 → v2 migration; the controls and editor limits.
- **Magikarp** (`Coaster - Niigata - Magikarp.svg`, 2026-11-30): its outline and fill share a curve drawn in opposite directions; cutting it left specks of curve 0.002 px long, one running backwards, a spike of no width the triangulator rejected. The flattener now folds curves shorter than the sliver width (0.05 px, was 0.001) into a neighbour, moving the neighbour's control point with its end. The `ShapeFlattener` contract and testkit check it; `fixtures/magikarp/magikarp.svg` fails the check on the old flattener.
- **Lugia** (`Awaji - Hyogo - Lugia.svg`, found while checking all 36 files in the folder): a needle 22 px long and at most 0.08 px wide, whose sides crossed once flattened at the 0.02 mm tolerance. The mesh now splits curves finer wherever flattened stretches cross or come within a thousandth of the tolerance (`step-studio-mesh/src/crossings.rs`). The `MeshBuilder` contract says so; its testkit has the needle as a case, which fails without the fix.
- **All 36 SVGs** in the user's Vectors folder build a 3MF and a STEP, at most 1 s each.
- **Goldens:** Dragonite and Charmander re-recorded after the speck change: same colours and slots, volumes within 0.008 mm³, fewer triangles. Gyarados and the image fixtures are unchanged.
- **Names:** Gyarados has `SkyBlue` and `SkyBlue2`, and Charmander `Olive` and `Olive2`: different colours whose nearest common name is the same, not near-duplicates.

## Acceptance
- `./ci.ps1` passes, with the new tests.
- The CLI builds both files without errors, with 9 colours (Gyarados) and 14 (Charmander), one black each, and no two colours that look the same.
- In the built-in browser, with the dev server, both SVGs open, the 3D preview renders, and the 3MF, STEP and SVG downloads work, with no console errors. For an SVG, the colour editor has no colour count and no 16-colour limit.
- Both 3MFs open in PrusaSlicer without repair warnings, one filament per colour.
- Dragonite and the image fixtures give the same output as before, unless a golden change is explained.
