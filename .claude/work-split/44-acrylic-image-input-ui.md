# 44: Acrylic: image input in the UI

**Scope:** acrylic applet · **Depends on:** 43, 38 · **Spec:** [`specs/acrylic-flat-to-paint.md`](../../specs/acrylic-flat-to-paint.md) ("Inputs", "Controls", "Preview tabs")

## Goal
The acrylic page accepts a **black-and-white image** (PNG, JPG, WebP) as well as an SVG, with the controls and tabs the spec gives only an image project.

## Deliverables
- **Upload:** accepts PNG, JPG, WebP and SVG. The note before upload still says black-and-white only and covers both inputs; a colour image is **not detected or refused** (the spec has no colour detection): the threshold simply splits it, and the note says so. Decoding goes through the kept `decode-image.ts`, in the session, not in the page.
- **Controls, image only:** **Threshold** (0.000–1.000, step 0.001, three decimals, number box for exact entry, default 0.450), **Thicken thin lines** (default on) with **Minimum line width** (0.25–1.2 mm, step 0.05, default 0.25 mm). The minimum line width exists only for thickening, so it is shown for an image and never for an SVG, which has no line-width check at all. For an SVG, threshold and thickening stay hidden.
- **Preview tabs (image):** **Original**, **Vector (SVG)** and **3D**, opening on **Vector (SVG)**; no **Mapped colours** tab. The Vector (SVG) tab shows the traced art, black on white, and is the SVG download.
- **Downloads (image):** 3MF (both slicers), STEP and **SVG**.
- **Saved projects:** the original image, the settings including the threshold and thickening settings, and `schemaVersion`; no edit log. Saved SVG projects from task 37 reopen unchanged.
- **Live feel:** moving the threshold shows the new traced art without a full page of work (debounced, and the previous result stays on screen until the new one is ready); say what is shown while it runs.

## Rules
- Svelte and TypeScript skills and `svelte-autofixer` for every changed file; shared controls reused where natural, separate components where reuse would need mode flags.
- Flat art's page and tests don't change behaviour.

## Acceptance
- `./ci.ps1` passes.
- In the built-in browser, dev server:
  - a black-and-white PNG opens on **Vector (SVG)**; moving the threshold changes the lines; thickening on and off differ at a thin line; the 3D tab shows the white base and black lines; the 3MF, STEP and SVG downloads work and match the CLI's output
  - an SVG still opens on **3D** with no threshold, thickening or Vector tab
  - a transparent PNG treats the transparent area as outside
  - a project saves and reopens with the same threshold and thickening settings
  - no console errors; no horizontal scroll at 390 px
