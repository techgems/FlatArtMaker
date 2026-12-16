# 54: Acrylic: upside-down choice and controls in the UI

**Scope:** acrylic applet · **Depends on:** 53, 37, 38, 45 · **Spec:** [`specs/acrylic-flat-to-paint.md`](../../specs/acrylic-flat-to-paint.md), as task 52 leaves it

**Blocked until the user provides the artwork** for the two choices (2026-12-16). Build with placeholders if useful, but the task isn't done until the user's artwork is in.

## Goal
Let the user pick the upside-down or right-side-up version right after upload, switch it later from the model page, and give the upside-down version its two sliders, its piece count with the single-object note, its two preview views and its downloads.

## The choice
- Shown after upload, once the file's checks pass (a refused file is never asked), before the pre-screen when the pre-screen is needed.
- Two choices, **Upside down** and **Right side up**, each with the user's artwork and a short line on what it makes. Upside down: the base and lines print apart; paint the base, press the lines in, glue them; best for continuous lines. Nothing proceeds until one is picked.
- **The upside-down option shows the piece count** (from task 53's count at upload) and a **prominent note** that it is optimised for single-object art.
- A role or choice is never shown by artwork or colour alone; each has its text label.
- A saved project opens on its model, never at the choice.
- **A way back** (set by the user, 2026-12-16): the model page names the version and links back to the choice, as **Change brightness threshold** links to the pre-screen. Switching keeps the file and the shared settings; the upside-down sliders keep their values.

## Controls, upside down only
- **Line art clearance:** default 0.1 mm, range and step from the spec.
- **Inlay depth:** its maximum follows B (half of it); lowering B lowers it.
- Both are ordinary settings: changing one re-runs the stages after it, and both save with the project.
- **Piece count** (set by the user, 2026-12-16): the model page shows how many black pieces (line pieces) the upside-down version prints (the base isn't counted), and updates when a setting changes it. Beside it, the same single-object note, less prominent than at the choice.

## Previews and downloads
- **3D preview** (set by the user, 2026-12-16), upside down only: a toggle between **Assembled** (the default: the pieces in place, as the STEP shows them) and **Exploded** (the lines beside the base, side by side, from the engine's layout in task 53). Both stay right side up, so the user never has to pan around to see anything; the preview differs from the 3MF on purpose.
- **Right side up has no toggle:** its preview is as today.
- The toggle goes through the `MeshViewer` interface; the UI never touches three.js directly.
- **Downloads:** the 3MF in both slicer formats (per plate, or two files for PrusaSlicer, as task 53 builds it) and the STEP. File names say which version they are.

## Code rules
- Svelte work follows `.claude/CLAUDE.md`: the Svelte skills first, `svelte-autofixer` clean on every changed file, state in the acrylic module's `.svelte.ts` classes, the engine reached only through `EngineClient`.
- The artwork lives in the acrylic module. The applet's screens follow its own UI, not the home page's landing-page rules.

## Acceptance
- `npm run check`, `npm run lint` and `npm test` pass; `./ci.ps1` passes.
- Tests: switching versions from the model page keeps the file and the settings; the piece count follows the engine's, at the choice and on the model page, and the single-object note shows in both places; the preview toggle swaps between the two layouts, and right side up shows no toggle; the choice blocks progress until made; it comes after a refusal check and before the pre-screen; the inlay depth's maximum follows B; both values and the version survive save and reopen; a project saved before this opens as right side up with no choice shown.
- Checked in the browser on the Dragonite SVG: the choice with the user's artwork, switching back and forth, both sliders, the piece count (5 black pieces) with its note at the choice and on the model page, both preview views (Exploded with the lines beside the base, nothing turned over), and all downloads.
- The right-side-up flow behaves as before, apart from the choice that now comes first.
