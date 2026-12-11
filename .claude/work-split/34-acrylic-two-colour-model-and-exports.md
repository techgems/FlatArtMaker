# 34: Acrylic: base and lines model, 3MF and STEP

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
