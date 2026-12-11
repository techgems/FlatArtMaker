# 38: Acrylic: page, upload, controls, previews and downloads

**Scope:** acrylic applet · **Depends on:** 37, 17 · **Spec:** [`specs/acrylic-flat-to-paint.md`](../../specs/acrylic-flat-to-paint.md) ("Inputs", "Controls", "Preview tabs", "Outputs"); the master spec's **UI shell**

## Goal
Open the applet: flip it from `soon` to `ready` and give it a page where the user uploads a hand-made black-and-white SVG, sets the heights, sees the 3D model and downloads the files.

## Deliverables
- **Registry:** `acrylic-flat-to-paint` becomes `status: 'ready'` with a lazy `page` (like flat art), so the router, sidebar and home page link to it. Update `registry.test.ts`.
- **Start screen:** the upload and the applet's **Recent projects**. Before upload it says the applet takes **black-and-white line art as an SVG** (colour images and colour SVGs aren't inputs, the spec says the UI states it before upload), that the user makes the SVG beforehand (for example **Inkscape: Path → Trace Bitmap**; check the menu path against the current version, and ask if it differs), and what an SVG may contain (as flat art's note). Image upload isn't offered yet (task 44).
- **Colour SVGs are accepted** (set by the user, 2026-12-07): the colour warning and the pre-screen are task 45's. Until 45 lands, this page builds the model for a `Ready` verdict and shows a plain "this SVG has more than two colours, choosing them comes later" message for `NeedsChoice`, with no half-open project.
- **Refusals:** unsupported SVG content (gradients, text and the rest, with the engine's message) and a PNG/JPG/WebP ("SVG only, for now"); neither leaves a half-open project.
- **Controls** (reuse the shared controls module where it fits, per the 60–70% DRY rule; write separate components where reuse would need a pile of mode flags):
  - line height C, base height B (**never 0**: the slider has no "no base" end), X/Y size
  - **Fill holes in base** (default on)
  - **Not shown:** a colour count, base colour or colour editor, and threshold and thickening (image only). The colour roles are task 45's.
  - changing a control re-runs only the stages after it (task 36's caching), with the same progress and error behaviour as flat art
- **Preview tabs (SVG):** **Original** and **3D**, opening on **3D**. The 3D tab shows the white base and black lines with the shared viewer and its backdrop (task 31); no new three.js code in the page.
- **Downloads:** 3MF with the slicer choice (**PrusaSlicer**, **Bambu Studio / Orca**) and STEP. **No SVG download** for an SVG project (spec).
- **Naming:** files are named from the project; parts in the 3MF and components in the STEP are `Base` and `Lines`.

## Rules
- Svelte and TypeScript skills and `svelte-autofixer` for every changed file, as in `.claude/CLAUDE.md`. The page imports other modules only through their `index.ts`.
- Flat art's page, controls and tests don't change behaviour.

## Acceptance
- `./ci.ps1` passes.
- In the built-in browser, dev server, with a fixture from `fixtures/acrylic/`:
  - `/acrylic-flat-to-paint` is in the sidebar as ready; the start screen shows the black-and-white SVG notice
  - a black-and-white SVG opens on **3D** with a white base and black raised lines; **Original** shows the SVG
  - an SVG with a gradient is refused naming it; a PNG is refused with the "SVG only" message; a two-colour SVG opens on 3D
  - changing C, B, size and Fill holes updates the model; B can't reach 0; there is no minimum line width control and no thin-line warning
  - the 3MF (both slicers) and STEP downloads work and match the CLI's output for the same settings
  - there is no SVG download, no colour control and no editor
  - the project saves, appears under **Recent projects**, and reopens with the same settings
  - no console errors; no horizontal scroll at 390 px
- `/` still loads no engine and no `.wasm`; its Lighthouse numbers (task 30) hold.
