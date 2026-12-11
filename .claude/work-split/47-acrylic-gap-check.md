# 47: Acrylic: refuse gaps in enclosing lines

**Scope:** acrylic applet · **Depends on:** 33 · **Spec:** [`specs/acrylic-flat-to-paint.md`](../../specs/acrylic-flat-to-paint.md) ("From an SVG" → **Gaps**, "Output model")

## Goal
Refuse an SVG whose lines have a **gap that lets outside in**: an outside area enclosed by the art except for an opening up to **5 px** wide in the 1024 px image space. The base fills only the outside areas the art fully encloses (task 34's "Fill holes in base"), so a gap of any width leaves every area behind it with no base. Set by the user, 2026-12-10. This check, not a colour count, is what refuses a black-only line drawing that can't be built (task 33 accepts one colour).

**Why it matters (measured 2026-12-10):** a square ring split by a bar, built with flat art's mesh builder at 100 mm. Closed, the base covers the whole square. With a gap in the outer line, the compartment behind it gets no base, and a gap of 0.06 mm printed (0.05 units of 100) loses it exactly as a 1-unit gap does. The user's real line art (`Awaji - Hyogo - Lugia.svg`, one black path) has a closed outline: its filled base covers 99.4% of the lid's disc; the rest is edge notches about 17 px wide, which are intended.

## Rules
- **Solid and outside:** after task 33, every face is Lines or Base; outside is where no face is. Both roles are solid: a drawn base shape under the lines seals the areas it covers, so only outside can leak.
- **Exterior:** the outside connected to the edge of the art bounds (pad by one cell so the outside around the art is one region).
- **Enclosed as drawn:** outside not connected to the exterior. These are the holes the base fills; they are fine.
- **Behind a gap:** close the solid over every opening up to **5 px** wide (a morphological closing: grow the solid by 2.5 px, find the exterior again, shrink back). An outside area that the closing cuts off from the exterior, and that was connected to it as drawn, is behind a gap. Anything of it the grown solid covers is part of the gap itself, not the area behind it.
- **Wider openings are intended** (notches in the outline, bays) and are left alone. A bay whose mouth is 5 px or narrower is indistinguishable from a gap, and is refused; that is the rule working, not a false alarm.
- **Image space, not millimetres:** 5 px of the 1024 px longest side (about 0.5%), so the X/Y size never changes the verdict: a file is accepted or refused once, at upload.
- **Ignore specks:** an area behind a gap smaller than a floor (start from 5 × 5 px; settle it with tests) is noise from rasterising near-touching shapes, not a gap worth refusing for.
- **Only gaps to outside.** Gaps between two areas to paint, where paint would run from one into the other, are not checked (spec, **Known limits**).
- **The message** says where: each gap's position as a share of the art's width and height (for example "near the top left, 22% across and 8% down"), and that the area behind it would have no base. The engine also returns the gaps as data (position and the area behind each, in image-space px) so the page can mark them later.
- **Pure and deterministic:** same SVG, same gaps.

## Deliverables
- **Domain:** a `Gap` type (where the opening is, and the area behind it) and the 5 px width and speck floor as named constants or a validated settings type. No new user setting: the width is fixed by the spec.
- **Port and adapter:** a new port named for what it does (for example `GapFinder`) with its documented contract and a `testkit` conformance suite, and one in-house adapter. The detected label map (task 33's input, one cell per image-space pixel) is the natural input; rasterising the role-coloured faces is the alternative. If `step-studio-raster`'s existing morphology (the opening behind the old thin-feature fix) fits, the adapter may reuse it, but a port change to `RasterStages` is a stop-and-flag. State the route in the Outcome.
- **Stage:** in `step-studio-pipelines`' `acrylic` module beside task 33's colour stage. Task 36 runs it after the colours are classified, before the mesh.
- **Fixtures** in `fixtures/acrylic/`: the closed ring and the gapped ring from the measurement above, a ring with gaps of about 1, 3 and 8 px in image space, an outline with notches wider than 5 px, a bay with a 3 px mouth, two enclosures with only one gapped, and a two-colour SVG with a drawn base shape under a gapped line.

## Open question (ask before closing)
- **Fill holes off:** with "Fill holes in base" off, no enclosed area gets a base, so a gap changes nothing. Should the check still refuse the file, or run only while holes are filled? The spec lists this under **Open questions**. Until answered, check always.

## Acceptance
- `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings` pass; the new port's conformance suite runs on its adapter.
- Tests cover:
  - closed ring: no gap
  - gaps of about 1 and 3 px: refused, the message naming where; a gap of 0.05 units of 100 (well under a pixel) refused too
  - an opening of about 8 px, and notches wider than 5 px: accepted, nothing filled
  - a bay with a 3 px mouth: refused
  - two enclosures, one gapped: refused for that one only, and the message names only it
  - a drawn base shape under a gapped line: accepted (no outside behind the gap)
  - specks under the floor: ignored
  - same input, same output
- Task 33's fixtures that are closed are all accepted.
- No change to flat art's behaviour: its tests and goldens are unchanged.
