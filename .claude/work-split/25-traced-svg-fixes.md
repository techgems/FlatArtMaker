# 25: Bug fixes for traced SVGs

**Depends on:** 22 · **Spec:** [`specs/flat-art.md`](../../specs/flat-art.md): Scope (Colour count), Pipeline step 3 (map colours, stable IDs), Pipeline step 8 (mesh), SVG import (Pipeline 3–4), UI (colour-mapping editor, Advanced)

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
- The CLI stops with `invalid input: a ring needs at least 3 points, got 2`. The error is raised in [`flatart-tri-itriangle/src/triangulator.rs`](../../crates/flatart-tri-itriangle/src/triangulator.rs), so the web app gets no 3D preview and no 3MF either.
- The earlier stages pass. `cargo run --release -p flatart-cli --example svg_check -- <file>` reports flatten with 67 fills, 101 faces, 104 borders and 2 junctions, then recolour with 95 faces and 98 borders.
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
Single-linkage merging of the distinct fills by ΔE (100 × OKLab distance, as `flatart-mapping` uses):

| File | Fills | ≤ 3 ΔE | ≤ 5 ΔE | ≤ 8 ΔE |
|---|---|---|---|---|
| Gyarados | 63 | 9 | **9** | 8 |
| Charmander | 67 | 15 | **14** | 11 |
| Dragonite (`dragonite-colored.svg`) | 13 | 13 | **13** | 13 |

- The widest family spans 4.5 ΔE, among near-blacks: OKLab's cube root spreads the darkest tones, so `#000000` and `#070402` are far apart in ΔE but look the same.
- Dragonite's closest two fills are 8.7 ΔE apart. 5 ΔE sits in the gap, which is why the spec uses it.

## Spec change (approved by the user, 2026-11-28; already in `specs/flat-art.md`)
- **SVG import, step 3:** fills within 5 ΔE of each other, directly or through a chain, are one detected colour, by colour alone (they don't need to touch). Its colour is the area-weighted mean of its fills.
- **SVG import, step 4:** the colour count starts at the number of detected colours.
- **No colour limit:** the hard limit of 16 output colours is gone, everywhere in the applet, not only for SVGs. The "Output colours" count runs from 1 to the number of detected colours.
- **One colour, wherever it appears:** separate areas of the same colour are one output colour, one filament slot and one part.
- **Stable IDs:** automatic and added output colours use separate ID ranges, whatever the count. Projects saved under the old scheme (automatic 0–15, added from 16) still open with the same colours.

## Deliverables
- **Fix finding 1 at its cause.** The likely places are the mesh builder's ring construction and the sliver rule in flattening; [`FlattenSettings`](../../crates/flatart-domain/src/settings.rs) holds `sliver: Px(0.05)`.
  - Don't just skip degenerate rings in the triangulator: a dropped face could leave a hole in the mesh.
  - If the fix moves the sliver threshold or makes it depend on the print size, that changes the spec, so ask.
- **Merge near-identical fills** (SVG import step 3) in the SVG colour detection (`flatart-vector`'s `rasterize`, or wherever the fill-to-detected-colour step lives). Recolour must give every face of a merged group the same output colour, so neighbouring faces merge into one body.
  - Only the adapter changes, unless a port has to. If a port changes, stop and flag it.
- **Drop the 16-colour limit.** This changes domain types, which the spec change approves:
  - `flatart-domain`: `MAX_OUTPUT_COLOURS`, `OutputColourId::FIRST_ADDED` and the check in `OutputPalette::new` ([`palette.rs`](../../crates/flatart-domain/src/palette.rs)); `OutputColourTarget`'s `max = 16` ([`settings.rs`](../../crates/flatart-domain/src/settings.rs)); `EditLog::next_output_id` ([`edit.rs`](../../crates/flatart-domain/src/edit.rs)).
  - The `ColourMapper` contract and its testkit; `flatart-mapping`.
  - `flatart-cli/src/job.rs`, which clamps the count to 1–16.
  - The web: `controls/utils/limits.ts`, the colour-mapping editor (the "n / 16" counter becomes a plain count, **+** and "+ New colour" are never disabled, the limit warning goes), and their tests.
  - **New ID scheme:** pick one where automatic IDs can't reach the added range at any count, and map old saved IDs (added colours from 16) onto it when a project loads. Describe it in the commit.
- **Regression tests from the two files.**
  - Copy them into `fixtures/` as `charmander/charmander.svg` and `gyarados/gyarados.svg`.
  - Tracked in git, with `.gitignore` exceptions next to Jolteon's and Dragonite's: approved by the user, 2026-11-28.
  - Tests:
    - Both build a 3MF and a STEP.
    - Every volume is closed.
    - The default output colour count is 9 for Gyarados and 14 for Charmander (confirm Charmander's by eye).
    - Separate areas of one colour share one output colour and one part (a unit test with two disjoint shapes of fills 2 ΔE apart, plus the Gyarados blacks).
    - Two fills 8 ΔE apart stay two colours.
    - More than 16 colours work end to end: an SVG with 20 clearly different fills gives 20 output colours, 20 parts and extruders 1–20.
    - A project saved with an added colour at ID 16 reopens with the same colours.
    - Dragonite's default colours are unchanged.
- Keep the existing goldens passing. If a golden changes, explain why in the commit.

## Acceptance
- `./ci.ps1` passes, with the new tests.
- The CLI builds both files without errors, with default colour counts of 9 (Gyarados) and 14 (Charmander), and no near-duplicate names (`Black2` and the like).
- In the built-in browser, with the dev server, both SVGs open, the 3D preview renders, and the 3MF, STEP and SVG downloads work, with no console errors. The colour editor allows more than 16 colours.
- Both 3MFs open in PrusaSlicer without repair warnings, one filament per colour.
- Dragonite and the image fixtures give the same output as before, unless a golden change is explained.
