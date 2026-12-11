# 42: Acrylic: thicken thin lines

**Scope:** acrylic applet · **Depends on:** 40 · **Spec:** [`specs/acrylic-flat-to-paint.md`](../../specs/acrylic-flat-to-paint.md) ("Controls", **Thicken thin lines**)

## Goal
For an **image**, widen any part of the lines narrower than the minimum line width, so printed lines are wide enough to hold paint back. It replaces flat art's old "Fix thin features", which went with image input.

## Rules (from the spec)
- **When on:** any line narrower than the minimum line width, **in any X/Y direction**, is widened to that width. The extra width comes **out of the base around it**. The piece's **outline never changes**. Wide lines are left as they are.
- **When off:** the lines are kept as traced.
- **Default:** on. **Minimum line width:** 0.25–1.2 mm, step 0.05, default 0.25 mm (`MinFeatureWidth`; the type can't hold less than 0.25 mm).
- **Image only.** An SVG is never thickened, and nothing checks its line widths either: that check was dropped on 2026-12-08 (spec, **Controls**, **From an SVG**).
- **The exact method is settled here, with tests.** Starting point: the pixel stages kept from flat art, `step-studio-raster`'s `printability` (upscale) and `thin` (morphological opening). Thickening is the opposite problem to an opening: take the lines, find what an opening by the minimum width loses, and add that back (or dilate the thin parts only). Choose by tests; the method must not widen wide lines, must not move the outline, and must not touch outside.

## Deliverables
- The stage behind a port (extend nothing in `RasterStages`' kept contract without flagging; a new port is preferred), conformance suite, adapter. Setting: `thicken: Option<MinFeatureWidth>` (`None` = off), converted through the print scale and the upscale. **This task adds it to `AcrylicSettings`:** task 33 deliberately left the minimum line width out, because the SVG path has no use for it. Bump the settings version; projects saved without it still load.
- Tests on synthetic images: a 1 px line, a 2 px line, a wide line, a diagonal line, two thin lines close together (they may merge; say how the base between them is handled), a line touching the outline, a closed ring whose inside becomes too small (the spec's known limit: small areas can close up; test that nothing crashes and say what happens).
- Property tests: output lines ⊇ input lines; outline unchanged; same input, same output.

## Acceptance
- `cargo test --workspace` and clippy pass.
- With thickening on, no line in the output is narrower than the minimum width (checked by the same opening that defines "thin"); with it off, the output equals the input.
- Flat art and the SVG path are untouched.
