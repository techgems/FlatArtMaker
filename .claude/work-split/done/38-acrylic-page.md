# 38: Acrylic: page, upload, controls, previews and downloads

**Completed:** 2026-12-11 · commit 3729a9c

**Scope:** acrylic applet · **Depends on:** 37, 17 · **Spec:** [`specs/acrylic-flat-to-paint.md`](../../../specs/acrylic-flat-to-paint.md) ("Inputs", "Controls", "Preview tabs", "Outputs"); the master spec's **UI shell**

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

## Outcome
- **Registry:** `acrylic-flat-to-paint` is `ready` with a lazy `page` (`modules/acrylic`). The sidebar, router and home page link to it; `registry.test.ts` expects both applets ready.
- **Page** (`modules/acrylic`, `AcrylicPage`): mirrors flat art's page on `AcrylicSession` (task 37). It has its own `Projects<AcrylicWork>`, follows `/acrylic-flat-to-paint/<id>`, and puts its own engine's version in the top bar badge.
  - **Start screen:** the black-and-white SVG notice (colour images and colour SVGs aren't inputs; make the SVG beforehand in **Inkscape: Path → Trace Bitmap**, still the menu path in Inkscape 1.x; what an SVG may contain), then **My projects** with the new-project card.
  - **Refusals:**
    - A PNG/JPG/WebP gets "… isn't an SVG. SVG only, for now …" through a `refuse` prop that `NewProjectCard` and `UploadZone` now take; flat art keeps its own.
    - Unsupported SVG content shows the engine's message, for example the gradient one.
    - A `needsChoice` verdict closes the session and shows "more than two colours … comes later", without creating a project.
  - **Controls** (`AcrylicControlsPanel`, `AcrylicControls`):
    - Line height C reuses flat art's colour-height limits.
    - Base height B runs 1–10 mm, so it never reaches 0.
    - Size reuses `SizeControl`, through a new `SizeSource` interface instead of flat art's controls type.
    - **Fill holes in base** is always on, with no control (set by the user, 2026-12-11, after this task closed). `withFixedSettings` in `modules/acrylic-session` turns it on for new projects, saved projects and every change. `specs/acrylic-flat-to-paint.md` ("Kept from flat art") still lists it as a control.
    - There is no colour, min-width, threshold or editor control.
  - **Defaults** (set by the user, 2026-12-11): a new project opens with **B 1 mm** and the art's **longest side at 200 mm** (200 × 200 for square art), from `ACRYLIC_DEFAULTS` in `modules/acrylic-session`. The session sends them to the engine right after loading, and the saved-settings fallback uses them too. The engine's and CLI's defaults (3.4 mm, 100 mm) are unchanged, so matching the CLI needs `--base-height 1 --size-x <width>`.
  - **Previews** (`AcrylicPreviewPanel`): **Original** and **3D**, opening on 3D. 3D is the shared viewer, through `MeshView` (split out of `ModelView`, which flat art still uses unchanged).
  - **Downloads:** `DownloadBar` takes `ready` and an optional `svg` flag. Flat art passes `svg`; acrylic shows the slicer choice, **Download 3MF** and **Download STEP**, with no SVG.
- **Shell:** the top bar's page items now have a 16rem flex basis, so under a long title ("Acrylic flat to paint") they wrap onto their own line at 390 px instead of overflowing. Wide screens are unchanged.
- **Project cards** (set by the user, 2026-12-11): thumbnails in **My projects** sit on white instead of the dark card. Line art and traced SVGs leave everything outside the drawing transparent, so their dark lines vanished. This is the shared `ProjectGrid`, so flat art's cards get white too.
- **Checks:**
  - `./ci.ps1` passes.
  - `npm test`: 28 files, 240 tests.
- **In the browser** (dev server, fixtures from `fixtures/acrylic/`):
  - The applet shows as ready in the sidebar, with the notice.
  - `black-and-white.svg` opens on 3D, with a white base and black lines; Original shows the SVG.
  - `gradient.svg` is refused, naming the gradient, and a PNG gets "SVG only".
  - `navy-on-cream.svg` opens on 3D. A four-colour SVG gets the "comes later" message, with no project.
  - Setting C to 8 raises the lines. Typing 0 for B gives 1.
  - X 200 sets Y to 200 and rescales the model, and Fill holes toggles.
  - There is no SVG button.
  - With C 8, B 1, 200 mm and no fill, the PrusaSlicer 3MF, the Bambu 3MF and the STEP are **byte-identical** to `stepstudio acrylic` with the same flags.
  - The project shows under My projects and reopens (by URL and by reload) with C 8, B 1, 200 × 200 and fill off.
  - No console errors on the current loads.
  - No horizontal scroll at 390 px on the acrylic start screen, the acrylic project, flat art's project and `/`.
- **`/`:**
  - The production build requests no `.wasm` and no worker. Scripts on the critical path come to about 95 kB gzipped: `index` and a new shared `context` chunk, the same code task 32 had in `index` and `check`.
  - Lighthouse 13.6.0, headless Edge, mobile, `vite preview`: accessibility **100**, best practices **100**, CLS 0.0025 on every run.
  - Performance ran 70–94 on this machine today. HEAD (2f44cae), built and measured alternately under the same load, scored 75–94, with the same simulated-LCP outliers (about 4.5–5.5 s; observed LCP 150–300 ms on the hero image). So the change doesn't move it; the machine was slower than for task 32's 97–98.
- **Found along the way:** the Vite dev server's Tailwind scan didn't see the new `modules/acrylic` folder until the server restarted (its grid classes were missing). The production build is unaffected.
