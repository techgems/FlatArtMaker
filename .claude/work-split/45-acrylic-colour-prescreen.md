# 45: Acrylic: colour pre-screen and colour warning

**Scope:** acrylic applet · **Depends on:** 33, 37, 38 · **Spec:** [`specs/acrylic-flat-to-paint.md`](../../specs/acrylic-flat-to-paint.md) ("From an SVG" → **Colours** and **Pre-screen**)

## Goal
When an uploaded SVG has **more than two colours** (or the engine can't decide, see task 33), stop before the 3D step and let the user say which colours are **Base** (white) and which are **Lines** (black). An SVG with one dark colour or two colours goes **straight to the 3D model**. Any SVG that isn't exactly black and white gets a warning saying so. Set by the user, 2026-12-07.

## Deliverables
- **Routing after upload:** the session (task 37) asks the engine for the colour inventory and verdict (task 33):
  - exactly black and white → straight to 3D, no warning
  - `Ready` but not black and white (two colours) → straight to 3D, with a **non-blocking warning** that says how each colour was read ("Dark blue is printed as the black lines; pale yellow as the white base") and that the user can change it
  - `NeedsChoice` → the pre-screen; no model is built until the user continues
- **Pre-screen** (a page state, not a modal):
  - a warning at the top: the SVG has more colours than black and white, nothing is rejected, and each colour needs a role
  - the SVG's picture with the choices applied live, black and white, so the user sees what the lines will be. Redraw from the detected label map the engine already returns (as flat art's editor does) and a role table; don't call the engine on every toggle
  - one row per detected colour, largest area first: swatch, hex, share of the art's area, and a **Base / Lines** control (a two-state toggle with text labels, never colour alone), preset to the engine's suggestion and marked "suggested". A hint says the suggestion is by lightness and can be wrong
  - hovering or focusing a row highlights where that colour is in the picture
  - **Continue**, disabled with a reason when no colour is Lines; **Back / upload another file**
- **After the pre-screen:** the roles are a setting. On the model page a **Colours** entry reopens the pre-screen (so the user can change roles later), and the model rebuilds from the classify stage (task 36's caching). Not shown for an exactly black-and-white SVG.
- **Saved projects:** the roles are stored (task 37); a reopened project goes straight to 3D with its roles, never back to the pre-screen unless asked.
- **Accessibility:** the role control is keyboard operable with a visible focus ring and an accessible name per colour ("Dark blue, Lines"); the warning is `role="status"`; the picture has a text alternative describing the choice counts.
- **Tests (Vitest):** the routing table above; role changes updating the preview mapping; Continue's disabled state; roles round-trip through saved settings.

## Rules
- Svelte and TypeScript skills and `svelte-autofixer` for every changed file; components display, state lives in `.svelte.ts` classes; other modules imported only through `index.ts`.
- Reuse flat art's colour swatch/chip components only where they fit without mode flags. Don't import flat art's colour-mapping editor: it does many-to-many mapping this applet doesn't have.

## Acceptance
- `./ci.ps1` passes.
- In the built-in browser, dev server, with the task 33 fixtures:
  - a black-and-white SVG opens straight on 3D, no warning
  - a two-colour SVG (dark blue and pale yellow) opens straight on 3D with the warning naming how they were read
  - a many-colour SVG opens the pre-screen with each colour preset to the HSL 0.50 suggestion; toggling a colour redraws the picture at once; Continue is disabled when every colour is Base
  - after Continue the 3D model matches the chosen roles; reopening **Colours** and changing one rebuilds it
  - a saved project reopens straight on 3D with the same roles
  - no console errors; no horizontal scroll at 390 px
