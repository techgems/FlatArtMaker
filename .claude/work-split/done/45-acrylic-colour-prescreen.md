# 45: Acrylic: colour pre-screen and colour warning

**Completed:** 2026-12-14 · commit 07bd5a3

**Scope:** acrylic applet · **Depends on:** 33, 37, 38 · **Spec:** [`specs/acrylic-flat-to-paint.md`](../../../specs/acrylic-flat-to-paint.md) ("From an SVG" → **Colours** and **Pre-screen**)

## Goal
When an uploaded SVG has **more than two colours** (or the engine can't decide, see task 33), stop before the 3D step and let the user say which colours are **Base** (white) and which are **Lines** (black). An SVG with one dark colour or two colours goes **straight to the 3D model**. Any SVG that isn't exactly black and white gets a warning saying so. Set by the user, 2026-12-07. The roles are set with a **Brightness slider**, and each row can still change one colour: set by the user, 2026-12-13.

## Deliverables
- **Engine** (set by the user, 2026-12-13): `AcrylicSettings` gains `brightnessCutoff` (a `BrightnessCutoff` domain type, an HSL lightness 0–1, default 0.50), saved with the project; a project saved without it opens at 0.50. The suggestion splits at it instead of the fixed 0.50, and a change re-runs from the classify stage. Each `InventoryColour` gains its `lightness`, so the pre-screen redraws without calling the engine.
- **Routing after upload:** the session (task 37) asks the engine for the colour inventory and verdict (task 33):
  - exactly black and white → straight to 3D, no button
  - `Ready` but not black and white (two colours) → straight to 3D, with a **Change brightness threshold** button that reopens the pre-screen. The model page lists no colours: the pre-screen is where they're shown (set by the user, 2026-12-14)
  - `NeedsChoice` → the pre-screen; no model is built until the user continues
- **Pre-screen** (a page state, not a modal):
  - a warning at the top: the SVG has more colours than black and white, nothing is rejected, and each colour needs a role
  - a **Brightness** slider, 0.00–1.00, step 0.01, starting at the saved cutoff: every colour darker than it is Lines, the rest Base. Moving it sets every row again
  - the SVG's picture with the choices applied live, black and white, so the user sees what the lines will be. Redraw from the detected label map the engine already returns (as flat art's editor does) and a role table; don't call the engine on every toggle
  - one row per detected colour, largest area first: swatch, hex, share of the art's area, and a **Base / Lines** control (a two-state toggle with text labels, never colour alone), preset by the slider and marked "suggested"; changing a row overrides that colour until the slider moves. A hint says the suggestion is by lightness and can be wrong
  - hovering or focusing a row highlights where that colour is in the picture
  - **Continue**, disabled with a reason when no colour is Lines; **Back / upload another file**
- **After the pre-screen:** the roles are a setting. On the model page a **Change brightness threshold** button reopens the pre-screen (so the user can change roles later), and the model rebuilds from the classify stage (task 36's caching). Not shown for an exactly black-and-white SVG.
- **Saved projects:** the roles are stored (task 37); a reopened project goes straight to 3D with its roles, never back to the pre-screen unless asked.
- **Accessibility:** the role control is keyboard operable with a visible focus ring and an accessible name per colour ("#1a2b6e, Lines"); the warning is `role="status"`; the picture has a text alternative describing the choice counts.
- **Tests (Vitest):** the routing table above; the slider presetting and re-setting every row; role changes updating the preview mapping; Continue's disabled state; roles round-trip through saved settings.

## Rules
- Svelte and TypeScript skills and `svelte-autofixer` for every changed file; components display, state lives in `.svelte.ts` classes; other modules imported only through `index.ts`.
- Reuse flat art's colour swatch/chip components only where they fit without mode flags. Don't import flat art's colour-mapping editor: it does many-to-many mapping this applet doesn't have.

## Acceptance
- `./ci.ps1` passes.
- In the built-in browser, dev server, with the task 33 fixtures:
  - a black-and-white SVG opens straight on 3D, with no button
  - a two-colour SVG (dark blue and pale yellow) opens straight on 3D with the **Change brightness threshold** button
  - a many-colour SVG opens the pre-screen with the slider at 0.50 and each colour preset by it; moving the slider re-sets every row and redraws the picture at once; toggling a colour redraws it at once; Continue is disabled when every colour is Base
  - after Continue the 3D model matches the chosen roles; reopening it with **Change brightness threshold** and changing one rebuilds it
  - a saved project reopens straight on 3D with the same roles, and its Colours entry shows the slider where it was left
  - no console errors; no horizontal scroll at 390 px

## Outcome
- **Engine** (Rust, set by the user 2026-12-13):
  - `BrightnessCutoff` (domain, over a new `Lightness` unit): an HSL lightness 0–1, default 0.50. Invalid values can't be constructed or deserialised.
  - `AcrylicSettings.brightnessCutoff`, saved with the project. A project saved before it opens at 0.50, with no schema bump.
  - `Role::suggested(lightness, cutoff)` replaces the fixed `LINES_BELOW`. The inventory stage splits suggestions at the settings' cutoff, and its cache key includes it, so a change re-runs from classify. The two-colour darkness rule is unchanged.
  - `InventoryColour.lightness` lets the pre-screen redraw without the engine.
  - Tests cover the split, the range, the old-JSON default, the round trip and an inventory at several cutoffs. The CLI passes the default and has no flag for the cutoff.
- **Routing** (`utils/route.ts`, `routeAfterOpen`): black and white → model with no button; decided but not black and white → model with the **Change brightness threshold** button (`colourWarning`); `needsChoice` → pre-screen.
- **Pre-screen** (`PreScreen` in `pre-screen.svelte.ts`, `AcrylicPreScreen.svelte`):
  - a `role="status"` warning
  - the **Brightness** slider (0.00–1.00, step 0.01, from the saved cutoff), whose move re-sets every row
  - one row per colour, largest first: swatch, hex, share, a Lines/Base pair of `aria-pressed` buttons named "#hex, Lines", and "suggested" while the row follows the slider
  - row hover or focus draws that colour's cells in the colour itself (black in the theme's cyan, so it shows on the lines; set by the user, 2026-12-14)
  - the picture: the detected label map painted in black and white on a canvas (`utils/paint-roles.ts`), redrawn locally on every change, with a text alternative giving the counts
  - **Continue**, disabled with its reason while no colour is Lines, sends the cutoff and a role for every colour
  - **Back** after upload leaves no project; **Cancel** from the model keeps it as it was.
- **Model page:** art that isn't exactly black and white shows one **Change brightness threshold** button, the last item in the settings column, with no colour list, which reopens the pre-screen with the slider and the user's own row choices restored. The colour list that was here first was dropped at the user's request, 2026-12-14.
- **Projects:** a new SVG that needs the pre-screen becomes a project on Continue. A saved project opens on 3D with its roles. One whose saved roles no longer decide every colour opens the pre-screen instead of being turned away. The old "comes later" notice (`NEEDS_CHOICE`) is gone.
- **Spec:** `specs/acrylic-flat-to-paint.md` now describes the slider (Colours → The suggestion, No threshold, Pre-screen, Controls → Colour roles, Saved projects), as the user asked.
- **Checks:**
  - `cargo test --workspace`, clippy and fmt pass.
  - `npm test`: 29 files, 255 tests, including the engine contract against the real WASM (lightness and cutoff case).
  - `npm run check` and `npm run lint` are clean.
  - The Svelte autofixer reports no issues on the new and changed components.
- **In the browser** (dev server, fixtures from `fixtures/acrylic/`):
  - `four-colours.svg` opens the pre-screen at 0.50, with black as Lines and white, red and blue as Base.
  - Brightness 0.6 makes red and blue Lines, and the picture redraws.
  - Blue set back to Base loses "suggested", and its row highlights its square.
  - Continue makes the project and opens 3D with red raised and blue as base.
  - A reload opens on 3D. Colours shows 0.6 and the blue override.
  - Changing roles and Continue rebuilds the model; Cancel keeps it.
  - All Base disables Continue with the reason.
  - `navy-on-cream.svg` opens on 3D with the **Change brightness threshold** button, which reopens the pre-screen.
  - `black-and-white.svg` opens on 3D with no button.
  - Back from a fresh pre-screen leaves no project.
  - No horizontal scroll at 390 px on the pre-screen or the model page, and no new console errors.
