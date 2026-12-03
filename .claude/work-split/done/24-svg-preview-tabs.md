# 24: Preview tabs for SVG projects

**Superseded by:** task 26 (2026-12-03). Flat art takes SVG only, so every project shows only Original and 3D, opening on 3D; the image-project rules below no longer apply.

**Depends on:** 22 · **Spec:** [`specs/flat-art.md`](../../../specs/flat-art.md): UI (Centre), SVG import (Edits and settings)

## Goal
A project that started from an SVG shows only two preview tabs: **Original** and **3D**. **Mapped colours** and **Vector (SVG)** are hidden. Image projects keep all four tabs.

## Why
Set by the user (2026-11-24).
- **Vector (SVG)** shows the generated SVG. For an SVG project that is the uploaded file again, after recolouring, which adds nothing.
- **Mapped colours** shows the raster label map. An SVG has no pixels of its own: its label map is a rasterisation made only so the colour editor works.

## Spec change (done)
Approved by the user and written on 2026-11-24, in [`specs/flat-art.md`](../../../specs/flat-art.md):
- **SVG import → Edits and settings → Preview tabs:** only Original and 3D; the project opens on 3D.
- **UI → Centre:** points to that rule.

## Where things are
- [`preview-tabs.svelte.ts`](../../../web/src/modules/preview-2d/preview-tabs.svelte.ts): `PREVIEW_TABS`, the fixed list of four tabs, and `PreviewTabs`, whose `current` starts at `'mapped'`.
- [`PreviewPanel.svelte`](../../../web/src/modules/preview-2d/components/PreviewPanel.svelte): renders the tab list and the open tab's view.
- [`session.svelte.ts`](../../../web/src/modules/session/session.svelte.ts): `session.source` is `'svg'` or `'image'`. `controls` already uses it to hide settings that don't apply to an SVG.

## Deliverables
- **Which tabs show depends on `session.source`.** Keep the rule in the `preview-2d` module's state, not in the component markup, and give it a unit test.
- **The open tab is always a visible one.**
  - When an SVG project opens, the open tab is **3D**: like Mapped colours for an image, it is the tab that shows the colour mapping.
  - If the open tab isn't visible (for example, `'mapped'` left over from an image project), fall back to the source's default.
  - When an image project opens after an SVG one, it opens on **Mapped colours**, as it does today.
  - `showOriginal()`, which runs after the colour editor's Confirm, keeps working for both sources.
- **Nothing else changes:**
  - the **Download SVG** button stays for both sources
  - the colour editor, the 3D view and the image flow
  - the thin-feature warning (an SVG project never has thin features)
- Follow the Svelte and TypeScript rules in `.claude/CLAUDE.md` (skills, autofixer).

## Acceptance
- `./ci.ps1` passes, with new unit tests for the visible tabs and the fallback.
- In the built-in browser, with the dev server:
  - Opening [`fixtures/dragonite/dragonite-colored.svg`](../../../fixtures/dragonite/dragonite-colored.svg) shows exactly two tabs, **Original** and **3D**, with **3D** open. Both render.
  - Editing colours and pressing Confirm switches to **Original**. **3D** then shows the new colours.
  - Reopening the SVG project from the projects list shows the same two tabs.
  - Opening an image project afterwards shows all four tabs, with **Mapped colours** open.
  - No console errors.
