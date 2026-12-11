# 47: Acrylic: refuse gaps in enclosing lines

**Completed:** 2026-12-11 · commit 18f4ab2

**Scope:** acrylic applet · **Depends on:** 33 · **Spec:** [`specs/acrylic-flat-to-paint.md`](../../../specs/acrylic-flat-to-paint.md) ("From an SVG" → **Gaps**, "Output model")

## Goal
Refuse an SVG whose lines have a **gap that lets outside in**: an outside area enclosed by the art except for an opening up to **5 px** wide in the 1024 px image space. The base fills only the outside areas the art fully encloses (task 34's "Fill holes in base"), so a gap of any width leaves every area behind it with no base. Set by the user, 2026-12-10. This check, not a colour count, is what refuses a black-only line drawing that can't be built (task 33 accepts one colour).

**Why it matters (measured 2026-12-10):** a square ring split by a bar, built with flat art's mesh builder at 100 mm. Closed, the base covers the whole square. With a gap in the outer line, the compartment behind it gets no base, and a gap of 0.06 mm printed (0.05 units of 100) loses it exactly as a 1-unit gap does. The user's real line art (`Awaji - Hyogo - Lugia.svg`, one black path) has a closed outline: its filled base covers 99.4% of the lid's disc; the rest is edge notches about 17 px wide, which are intended.

## Rules
- **Solid and outside:** after task 33, every face is Lines or Base; outside is where no face is. Both roles are solid: a drawn base shape under the lines seals the areas it covers, so only outside can leak.
- **Exterior:** the outside connected to the edge of the art bounds (pad by one cell so the outside around the art is one region).
- **Enclosed as drawn:** outside not connected to the exterior. These are the holes the base fills; they are fine.
- **Behind a gap:** close the solid over every opening up to a width W (grow the solid by W/2, find the exterior again). Outside that the closing cuts off from the exterior, and that was connected to it as drawn, is cut off. Of it, only the cells farther than W from the exterior left after closing, walking through outside, are **behind** the gap: the rest is the opening itself, or a notch or bay the closing filled in.
- **Two rules** (spec, changed by the user 2026-12-11: the lines must close into a closed outline):
  - **narrow:** W = 5 px, at least 25 px² behind
  - **wide:** W = 120 px, at least 10,000 px² behind; catches an outline left unfinished, such as the user's `Gap on external.svg` (a Lugia lid with ~110 px of its ring missing)
  - Both run; a wide break found within 120 px of a narrow gap is the same gap and is reported once.
- **Shallow openings are intended** (notches in the outline, bays no deeper than they are wide) and are left alone. A bay whose mouth is 5 px or narrower is indistinguishable from a gap, and is refused; that is the rule working, not a false alarm.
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

## Open question (answered)
- **Fill holes off:** with "Fill holes in base" off, no enclosed area gets a base, so a gap changes nothing. Should the check still refuse the file, or run only while holes are filled? **Answered by the user, 2026-12-11: always refuse.** The spec now says so under **Gaps** ("Always checked").

## Outcome
- **Route:** the detected label map (one cell per image-space pixel) through a new port, not `RasterStages`, so no port changed. `step-studio-raster`'s morphology wasn't reused; the closing is the adapter's own.
- **Spec change (user, 2026-12-11):** the lines must close into an outline. The user's `Gap on external.svg` (a Lugia lid with ~110 px of its ring missing) passed the 5 px rule, yet lost the base under a band of about 8% of the image. A second rule now catches wide breaks; the spec's **Gaps** section, **Known limits** and History say so, and its open question is gone.
- **Domain:** `Gap { at: PxPoint, behind }` (behind in px²) and `GapSettings { width, min_behind }`, with `NARROW` (5 px, 25 px²) and `WIDE` (120 px, 10,000 px²) (`crates/step-studio-domain/src/acrylic.rs`).
- **Port:** `GapFinder` (`crates/step-studio-ports/src/gap_finder.rs`) with its contract, and its suite in `testkit::gap_finder`, including depth cases at a 20 px width.
- **Adapter:** new crate `step-studio-gaps`, `ClosingGapFinder`:
  - covers outside cells within width/2 plus half a cell of a solid cell's centre, by a Euclidean distance transform, so the cost doesn't grow with the width; openings of 5 px close and 7 px don't
  - floods the exterior before and after
  - counts only cut-off cells farther than the width from the exterior left after closing, walking through outside, so notches and shallow bays the closing fills don't count
  - each area of at least `min_behind` is a gap, placed at the outer end of its opening
- **Stage:** `step_studio_pipelines::acrylic::gaps`: `find` runs both rules and reports a wide break within 120 px of a narrow gap once; `refuse` names each gap's place by thirds with percentages. Task 36 runs them after the colour stage.
- **Wiring:** `step-studio-cli` names the adapter. The WASM crate will name it in task 36.
- **Fixtures:** in `fixtures/acrylic/`: closed-ring, gap-1px, gap-3px, gap-8px, gap-tiny (0.05 units of 100), notches, bay-3px, base-under-gap, speck, closed-lid, unfinished-lid. The rings each have two compartments, so the two-enclosure case is gap-3px. The lids stand in for the user's file, which stays out of the repo: a ring round a closed inner line, closed or with ~110 px missing at the top left.
- **Tests:** 12 in `crates/step-studio-cli/tests/acrylic_gaps.rs`, 5 unit tests for the stage, 4 for the closing.
- **Sub-pixel gaps:** the label map keeps an outside column for the 0.05-unit gap, so it is refused like the others.
- **Real art (checked with a temporary example, since deleted):**
  - `Gap on external.svg` is refused: "a gap (near the top left, 26% across and 6% down)", where the user circled it.
  - All 37 SVGs in `Pokelids/Vectors/Done in 3D` are accepted.
  - Both rules take about 90 ms at 1024² in a release build, on top of detection.

## Acceptance
- `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings` pass; the new port's conformance suite runs on its adapter.
- Tests cover:
  - closed ring: no gap
  - gaps of about 1 and 3 px: refused, the message naming where; a gap of 0.05 units of 100 (well under a pixel) refused too
  - notches wider than 5 px: accepted, nothing filled
  - an opening of about 8 px, and the user's `Gap on external.svg`: refused as wide breaks (changed 2026-12-11; before, an 8 px opening was accepted)
  - the user's closed lids in `Pokelids/Vectors/Done in 3D`: accepted
  - a bay with a 3 px mouth: refused
  - two enclosures, one gapped: refused for that one only, and the message names only it
  - a drawn base shape under a gapped line: accepted (no outside behind the gap)
  - specks under the floor: ignored
  - same input, same output
- Task 33's fixtures that are closed are all accepted.
- No change to flat art's behaviour: its tests and goldens are unchanged.
