# 34: Acrylic: base and lines model, 3MF and STEP

**Completed:** 2026-12-11 · commit ba0c3fd

**Scope:** acrylic applet · **Depends on:** 33, 10, 12, 19 · **Spec:** [`specs/acrylic-flat-to-paint.md`](../../specs/acrylic-flat-to-paint.md) ("Output model", "Outputs")

## Goal
From the two-label map of task 33, build the physical model and the two downloads the SVG path has: **3MF** (both slicer formats) and **STEP**.

## The model (from the spec)
- **Base,** white, z = 0 to B. **Always present** (B is never 0). Outline: the outer edge of everything that isn't outside. **Holes filled by default** (`fill_base_holes`, as flat art's "Fill holes in base"): the areas inside the lines often count as outside, as in a black-only SVG, and the base must go under them.
- **Lines,** black, z = B to B + C: the line faces as straight extrusions.
- **White (base) faces have no geometry of their own.** They are base top face between the lines. This differs from flat art, where the base colour's faces are a raised colour layer. Don't raise them.
- **No geometry for the areas to paint.** Nothing marks them.
- **Limits:** solids only, straight extrusions only, each mesh closed with no self-intersections (as flat art).

## Outputs
- **3MF**, in both dialects (`prusa`, `bambu`): two parts, `Base` (white) on **extruder 1** and `Lines` (black) on **extruder 2**, with the fixed palette. Reuse the `SlicerDialect` adapters and the exporter. The dialect contract says "one part per output colour, plus a part named `Base`"; here the two parts are `Base` and `Lines` and no colour part sits on the base's extruder. If that needs a dialect contract change, stop and flag it.
- **STEP:** a root part with a `Base` component and a `Lines` component, grouped-bodies structure as flat art (one solid per island; `Base`, `Base-1`, … and `Lines`, `Lines-1`, … numbered by area, largest first, ties top-to-bottom then left-to-right).
- **No SVG** from an SVG project (spec). The SVG output belongs to the image path (task 43).

## Approach (recommended)
Reuse the `MeshBuilder` and the STEP exporter, giving them the two-label map as a `VectorModel` with two output colours and a base whose own colour has no faces. If either port or `VectorModel` would change shape, stop and flag it rather than bending flat art's meaning ("base colour faces are a colour layer"). A new small in-house builder crate behind the existing `MeshBuilder` port is acceptable if flat art's builder can't serve both cleanly; prefer duplication to a mode flag.

## Spec note to raise with the user
The acrylic spec cites "Pipeline steps 8 and 9" for building the mesh and the 3MF. Flat art's Pipeline now numbers those steps 6 and 7 (the numbering changed when image input was dropped). Don't edit the spec; say so in the Outcome.

## Acceptance
- `cargo test --workspace` and clippy pass; the mesh builder's and exporters' conformance suites run on anything new.
- Golden tests on the task 33 fixtures:
  - 3MF for both slicers: two parts, `Base` on extruder 1 and `Lines` on extruder 2, deterministic bytes; the file opens in PrusaSlicer and Bambu Studio / Orca (checked by the user with the real slicers, as milestone 0 did, or marked unchecked)
  - STEP: `Base` and `Lines` components only; every body a `MANIFOLD_SOLID_BREP`; z ranges 0–B and B–(B+C)
  - base present for every fixture; holes filled with the option on, left open with it off
  - white faces add no triangles
- Flat art's goldens and tests are unchanged.

## Outcome
- **Route:** flat art's `MeshBuilder` (`Extruder`) and `StepExporter` serve both applets. The user approved one domain change (2026-12-11): `Extrusion.base_colour_layer` (serde default `true`; flat art sets `true`). With a base and the flag off, the base colour gets no colour part: its faces are only the base's top face. The `MeshBuilder` contract and its `testkit` suite cover it (with and without a base), and `step-studio-step-truck` has its own test. No port signature changed. The user noted that the domain will later split into per-applet models; this flag is the stopgap until then.
- **Base minimum:** `acrylic::BaseHeight` is 1 to 10 mm, inclusive (the user's rule: the acrylic base is mandatory, at least 1 mm). It is re-exported from the domain crate. `AcrylicSettings.base_height` uses it, and deserialising rejects anything below 1 mm.
- **STEP fill fix (shared adapter):** with "Fill holes in base" on, `step-studio-step-truck` used to fill only along each hole's own loop. Art inside a hole (every island of a black-only SVG) stayed a separate base body, and Umbreon's base came out as 26 bodies. Now `loops::enclosed` keeps only the art's outermost outlines and covers everything inside them, as the 3MF's mesh already did. The new fixture `island-in-ring.svg` and its test pin this down. Flat art's goldens are unchanged.
- **Model stage:** `step-studio-pipelines/src/acrylic/model.rs`: `vector_model(borders, settings)` (fixed palette, base always `Some(B)`, `base_colour_layer: false`) and `mesh_settings(settings)`.
- **Dialect contract:** unchanged. It already says "one part per `MeshPart`", so `Base` takes slot 1 and `Lines` slot 2, because only colours with parts take slots.
- **Tests:** `crates/step-studio-cli/tests/acrylic_exports.rs` checks task 33's ready fixtures and task 47's `closed-ring`. Goldens are in `fixtures/acrylic/expected/`.
  - Parts `Base` (z 0–B, slot 1) and `Lines` (z B–B+C, slot 2) only, and both meshes are watertight.
  - White faces add no triangles: the parts equal flat art's minus its White part.
  - With the option on, holes are filled (closed-ring: the whole square). With it off, they stay open (the base is the lines' outline).
  - The 3MF puts `Base` on extruder 1 and `Lines` on extruder 2 in both dialects.
  - The STEP has products `[name, Base, Lines]`, one `Lines` body per area of lines, every body a `MANIFOLD_SOLID_BREP`, and z from 0 to B+C. All downloads are deterministic.
- **Umbreon run** (the user's SVG, kept out of the repo, run with `cargo run -p step-studio-cli --example acrylic_export -- <svg> <out dir> [size x] [B] [C] [reference .step]`): no gaps; one colour, black, read as lines; a base of 7,808 mm² with its holes filled, under 3,577 mm² of lines. The STEP has `Base` × 1 and `Lines` × 26, the same structure as `Umbreon v4.step`. The checker can't read the reference file ("no schema"), so no automatic comparison.
- **Slicer check:** done by the user on 2026-12-11, with Umbreon's 3MF files: the Prusa file in PrusaSlicer, and the Bambu file in OrcaSlicer, because Bambu Studio isn't installed. Both look right. To make the fixtures' files for checking, run `UPDATE_GOLDEN=1 cargo test -p step-studio-cli --test acrylic_exports`; it writes them to `target/golden/acrylic-*`.
- **Compared with the user's example (`Umbreon v4.step`):**
  - The structure matches: a root with a holes-filled `Base` slab and one solid per area of lines above it, and no white component.
  - Differences:
    - The user's line component is named `Black`. Ours is `Lines`, as the spec and task 33 name it.
    - The example's base runs from −1.4 to 0, while ours runs from 0 to B, as both specs put it.
    - The 3MF object is still named `FlatArt` (`step-studio-3mf`'s `OBJECT_NAME`).
- **Spec notes for the user (not edited):**
  - The acrylic spec cites "Pipeline steps 8 and 9"; flat art now numbers them 6 and 7.
  - "Output model" says "B can't be 0 here". The user's 1 mm minimum isn't in the spec yet.
