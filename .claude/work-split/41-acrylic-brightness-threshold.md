# 41: Acrylic: brightness threshold

**Scope:** acrylic applet · **Depends on:** 40 · **Spec:** [`specs/acrylic-flat-to-paint.md`](../../specs/acrylic-flat-to-paint.md) ("From an image", **Threshold control**)

## Goal
Split a black-and-white image's pixels into **lines**, **base** and **outside** by brightness. This is the first stage of the image path and the only new pixel stage besides thickening (task 42).

## Rules (from the spec, as task 40 settles them)
- **Outside:** a transparent background marks outside. `step-studio-raster`'s `load` already turns alpha into outside and finds the art bounds; reuse it.
- **Lines / base:** darker than the threshold is **lines**; everything else that isn't outside is **base**.
- **Threshold:** a domain type (`Threshold`), 0.000–1.000, **step 0.001, three decimals**, default **0.450**. Invalid values can't be constructed, on construction or when deserialising. The brightness formula is the one task 40 wrote into the spec.
- **An ordinary setting:** changing it re-runs the stages after it.
- **Output:** a two-label `LabelMap` (lines / base / outside) in the same label vocabulary as task 33, so everything after it is shared with the SVG path.

## Deliverables
- The stage and its settings. Prefer a **new** port beside `RasterStages` (for example `BrightnessSplitter`) with its contract and `testkit` suite, plus one in-house adapter (it may live in `step-studio-raster`'s family but as its own crate if the port rule needs it). Adding a method to `RasterStages` changes a kept port: stop and flag it instead.
- Unit and property tests: a ramp image splits where the formula says, at 0.001 steps; exactly-at-threshold behaviour is as written in the spec; transparent pixels are always outside whatever the threshold; the result never has an unlabelled pixel; same input, same output.
- A fixture: a small scanned-style black-and-white PNG (anti-aliased edges, grey noise) in `fixtures/acrylic/`.

## Acceptance
- `cargo test --workspace` and clippy pass; the conformance suite runs on the adapter.
- Threshold 0.000 gives no lines and threshold 1.000 gives everything opaque as lines (or as the spec's formula says; state which in the Outcome).
- Flat art and the SVG path are untouched: their goldens are byte-identical.
