# 30: Home page

**Completed:** 2026-12-04 · commit 44dd5b1

**Scope:** sitewide (the home page at `/`) · **Depends on:** 29 · **Spec:** [`SPEC.md`](../../../SPEC.md) ("UI shell"); skill [`landing-page-design`](../../skills/landing-page-design/SKILL.md)

## Goal
Replace 29's placeholder at `/` with StepStudio's real home page. It says what StepStudio does, leads with **editable STEP files for CAD** (3MF comes second, per the spec's positioning) and gets the visitor into an applet. It's built with the `landing-page-design` skill, inside 29's shell and 28's theme.

## Content is decided with the user first
The spec says the home page's content is "still being refined with the user". The build doesn't start until steps 1 and 2 are done and approved.

### 1. Intake (skill A1)
Ask in one batch, giving a recommended answer for each. Questions already answered in an earlier session are restated, not re-asked.
- **Who the page serves:**
  - first-time visitors (the marketing page)
  - returning users (an applet launcher)
  - both: a marketing page above, applet cards and "continue where you left off" below
  - *Recommend both.*
- **Product direction:** memory says the end product is a paid desktop app (Tauri), with the website as a limited demo. Does the home page say that now ("Try it in your browser", plus a desktop app coming), or describe only the web app until the desktop app exists? This decides the primary call to action. *Recommend the web app only for now, with the primary action to open Flat art, and no price or desktop claims until they're specced.*
- **The one primary action** and what counts as a conversion. *Recommend opening an applet and starting a project.*
- **Audience:** multi-material printing hobbyists (Bambu AMS, Prusa MMU), CAD users who want editable STEP files (Fusion, Onshape, FreeCAD), or both? Which comes first?
- **The problem to lead with,** and the top three objections. *Guesses: "Will my slicer or CAD accept it?", "Does it handle my art?", "Is it free and private?"*
- **Traffic sources:** search, Reddit, MakerWorld or Printables, YouTube?
- **Proof that exists:** Dragonite, Charmander or Gyarados before and after; a screenshot of the STEP open in CAD; a print photo; a public repo. The skill (B8) bans invented testimonials, numbers and logos. Anything missing becomes a marked placeholder or is left out.
- **Risk reversal we can truthfully claim:** free, no account, nothing uploaded, works offline once loaded? Each must be true per `SPEC.md`.
- **Voice:** technical and precise, or casual maker.
- **Logo or wordmark:** is there one, or should a simple wordmark and favicon be part of this task?

### 2. Proposal (skill "Output format")
Write these into this task file under **Approved content** and get the user's yes before building:
1. page outline
2. hero copy: headline, subheadline, call to action, proof line
3. three to five benefits
4. how it works, in three steps (for flat art: upload a colour SVG → adjust colours and size → download STEP, 3MF or SVG)
5. FAQ, with six to twelve questions answered only from `SPEC.md` and `specs/flat-art.md`
6. SEO: index or noindex, plus title and meta description (hand these to task 23)
7. layout type (A to D) and why

## Intake answers (user, 2026-12-04)
- **Page role:** both. A marketing page on top; applet cards and a "continue where you left off" row below.
- **Desktop app:** not mentioned. The page describes the web app as a **free open beta** (true per `SPEC.md` "Open beta"). No prices, no desktop claims.
- **Primary action:** "Open flat art". A conversion is opening flat art and starting a project.
- **Audience:** one audience, makers who both model and print: they design in CAD (Fusion, Onshape) and print in several colours (AMS, MMU). The headline sells the editable STEP; 3MF is the second benefit.
- **Hero and proof art:** Dragonite is fine for now. The user will supply original art later (see **Later step: replace the Dragonite art**).
- **Assumed, not asked** (change any of them when approving):
  - **Traffic:** search, plus maker communities (Reddit, Printables, MakerWorld). So the page is indexed.
  - **Objections:** "Will my CAD app and slicer open it?", "Does it handle my art?", "Is it free and private?"
  - **Voice:** technical and plain. Exact names of apps and menus, no hype.
  - **Logo:** the sidebar's orange "S" mark plus the word StepStudio. The favicon stays with task 23.
  - **Proof:** only Dragonite's before and after. No testimonials, numbers, logos or CAD screenshots exist, so none appear.

## Approved content
**Status: approved by the user, 2026-12-04.** Every claim cites its source in `SPEC.md` or `specs/flat-art.md`.

### 1. Page outline
1. **Hero:** headline, subheadline, "Open flat art", proof line; Dragonite's 3D render beside the text.
2. **Benefits:** five cards.
3. **Tagline reveal** (B11).
4. **How it works:** three steps.
5. **Proof:** Dragonite before (the SVG) and after (the 3D model).
6. **Your applets:** a card per ready applet from the registry, then "Continue where you left off": each applet's most recent project, shown only when there is one.
7. **FAQ:** ten questions.
8. **Final call to action:** the hero's button and proof line again.

### 2. Hero copy
- **Headline** (two lines): "Turn flat colour art into / STEP files you can edit"
- **Subheadline:** "Upload a colour SVG and get a STEP with real curves for Fusion or Onshape, plus a colour separated 3MF for PrusaSlicer or Bambu Studio."
- **Call to action:** "Open flat art"
- **Proof line:** "Free open beta · No account · Nothing leaves your browser"

Sources: `specs/flat-art.md` "Scope and constraints" (outputs, slicers, Fusion and Onshape); `SPEC.md` "Open beta", "Rules for every applet" (no server).

### 3. Benefits
1. **Edit it in CAD.** The STEP has real curves, not a mesh, so you can resize, cut or extrude it in Fusion or Onshape.
2. **One part per colour.** The 3MF opens with each colour as its own body on its own extruder, numbered 1, 2, 3 with no gaps. Pick PrusaSlicer, or Bambu Studio and Orca, when you download.
3. **Every colour counts.** Each colour in your SVG starts as its own filament, with no limit. Lower the colour count to merge the closest ones, or remap them in the colour editor.
4. **Your size, your layers.** Set the print size in millimetres and the base and colour layer heights. The proportions follow your art.
5. **Private by default.** Everything runs in your browser. Nothing is uploaded, and projects save on your device as you work.

Sources: flat-art "Scope and constraints", "UI (single page)", "Colour-mapping editor"; master "Rules for every applet", "Saved projects".

### 4. How it works
1. **Upload a colour SVG.** Export it from Affinity, Illustrator or Inkscape. Have a PNG? Trace it in Affinity or Inkscape first.
2. **Set colours and size.** Choose how many colours to keep, the print size and the layer heights, and check the 3D preview.
3. **Download.** STEP for CAD, 3MF for your slicer, or the generated colour SVG.

### 5. FAQ
1. **Is StepStudio free?** Yes. It's in open beta, and every feature is free to use with no limits.
2. **Do I need an account?** No. There's no server: your files never leave your browser, and projects save on this device.
3. **Where are my projects saved?** In your browser's storage, automatically, as you work. Clearing this site's data deletes them.
4. **What art works best?** Flat, vector style art in solid colours, like logos, badges and stickers. Photos and gradients aren't supported.
5. **I only have a PNG or JPG. What now?** Trace it into an SVG first: in Affinity (free), use Vector → Image Trace; in Inkscape, use Path → Trace Bitmap.
6. **Which CAD apps open the STEP?** It's built to open cleanly in Fusion, and should open in Onshape too.
7. **Which slicers does the 3MF work with?** PrusaSlicer, and Bambu Studio and Orca slicers. You pick the format when you download.
8. **How many colours can my art have?** As many as it shows. Each colour becomes one filament slot, and you can lower the count to merge similar colours.
9. **Why was my SVG refused?** Text, gradients, patterns, embedded images, masks, filters and partial transparency aren't supported, and the message says which one it found. Convert text to paths before exporting.
10. **How big can I print?** The longest side can be 20 to 300 mm. The other side follows your art's proportions.

Sources: master "Open beta", "Rules for every applet", "Saved projects"; flat-art "Scope and constraints", "SVG input", "UI (single page)"; the size range from the size control.

### 6. SEO and AEO (hand to task 23)
- **Index** the home page: it's evergreen and matches search intent.
- **Title:** "StepStudio: flat art to editable STEP and 3MF files"
- **Meta description:** "Turn a flat colour SVG into a STEP you can edit in Fusion or Onshape and a colour separated 3MF for PrusaSlicer or Bambu Studio. Free, in your browser."
- The FAQ is plain questions and answers on the page; task 23 decides on FAQ schema.

### 7. Layout
**A, classic hero plus sections.** One screenshot of the 3D tab shows what flat art does, and visitors come from search and maker communities with mixed intent, so a long story (B), a bare conversion page (C) or a comparison (D) don't fit.

### Tagline reveal (B11)
"Flat art goes in. / A model you can keep editing comes out."

### Visual decisions that override the skill
- **Colours:** the orange and cyan theme tokens from task 28, not the skill's dark background list.
- **Icons:** Lucide (task 28), not Phosphor, Solar or Iconamoon.
- **Navigation:** the shell's sidebar from task 29, not the skill's floating bar (B7).

## Later step: replace the Dragonite art
Added at the user's request, 2026-12-04. **Not part of this task's acceptance.**
- [ ] When the user supplies original art, replace the Dragonite hero and proof images with renders of it. Until then the images are Dragonite.
- The swap touches only these: the four images in `web/public/home/` (`dragonite-model.webp` 992 px and `-640`, `dragonite-svg.webp` 720 px and `-540`), `PICTURES` and the proof caption in `web/src/modules/home/content.ts` (file names, sizes, alt text, the colour count), and the hero preload in `web/index.html`.
- **Updated by task 48 (2026-12-15):** the Proof section is gone and its pictures moved into the "What can you make?" cards. The Dragonite files are now `dragonite-model.webp` and `-640` (hero and flat art's card), `dragonite-svg-540.webp` and `-300` (the card's inset; the 720 px one was removed), with `HERO_PICTURE` and flat art's entry in `MAKE_CARDS` in `content.ts` (including its "13 colours" and "13 parts" chips). Acrylic's card uses the Zelda stand-in, also from someone else's game: `zelda-model.webp` and `-640`, `zelda-svg.webp` (450 px) and `-300`, made as task 48 records. Replacing the hero itself is now [task 49](../49-define-the-home-hero.md).
- To make the images the same way: open the art in flat art at a 1600×1000 viewport, copy the 3D canvas right after a render (the viewer renders when the camera moves), crop to the model, and encode WebP at 0.86 (model) or 0.8 (SVG).

## Build (after approval)
- **Module:** a `home` module (`src/modules/home/`), lazy-loaded through 29's registry and routes like an applet page. It loads no engine and no WASM.
- **Section by section** in the skill's order (A6): hero, benefits, how it works, proof, FAQ, final call to action. Include the skill's tagline reveal (B11), with a `prefers-reduced-motion` fallback. Each section is its own component.
- **Applets:** a card per `ready` applet, read from 29's registry (name, one line, icon, link), never hard-coded. If the user chose "both" in intake, add one "continue" row per applet with its most recent project, read through `ProjectStore`.
- **Visual rules:** follow the skill's Part B, except where `SPEC.md` "UI shell" or task 28's answers differ (the orange and cyan theme, the font, the icon set). Spec and user decisions win.
- **Hero visual:** a real screenshot or render of flat art's output (Dragonite in the 3D tab, or the STEP in CAD), exported as an optimised image in `web/public/` with alt text. No stock art.
- **Truth:** every claim traces to `SPEC.md` or `specs/flat-art.md`. Nothing about the desktop app, prices or other applets unless intake approved it.
- **Ship items from skill B10 that belong here:** the skip-to-content link, alt text, semantic sections and a check at 390 px. The `<title>`, meta description, `og:image` and favicon go to 23 unless the user folds them in.

## Checklist (skill quick checklist, 2026-12-04)
**Strategy**
- [x] One offer, one audience, one primary action: "Open flat art".
- [x] No competing calls to action above the fold. The sidebar is navigation.
- [x] Specific numbers: 20 to 300 mm, 13 colours, extruders 1, 2, 3.
- [x] Risk reversal: free open beta, no account, nothing leaves your browser (beside both buttons).
- [x] Proof next to the claim: the hero render sits under the headline; before and after has its own section.
- [x] Layout A, chosen in **Approved content**.

**Visual**
- [x] Geist only; no italics; semibold at most.
- [x] No hyphens in the copy (a unit test checks `content.ts`, and the registry's applet lines were reworded). Headings use `text-balance`, body copy `text-pretty`.
- [x] Every size is a named text style (`src/shared/styles/text-styles.css`), each one Tailwind scale step.
- [x] Spacing only from the table (Tailwind steps 1, 2, 3, 4, 6, 8, 12, 16, 24).
- [x] Nested radii: every inner shape sits 24 px or more inside its card, so the formula leaves it unchanged.
- [x] No single sided borders; no background gradients. The hero heading has the white to #9B9B9B text gradient.
- [x] Hero heading and subheading capped at 680 px; the headline breaks between its two halves (Heading 1 from 1024 px, where each half fits).
- [x] Transitions use the base curve (`ease-weighted`); reveals use `IntersectionObserver`.
- [x] Tagline reveal: two lines, words light one at a time, static under reduced motion.
- [x] No invented facts. The "13 colours" caption was counted from flat art's output.
- [x] Checked at 390 px: no overflow, the button ends at 385 px of 844.

**Content and ship**
- [x] Real copy, no banned filler words.
- [x] States: hover, active (`scale-98`) and focus rings on every link; a skeleton while the continue row loads.
- [x] No dead links; the sidebar marks Home as current.
- [x] Not-found view (task 29), alt text on both pictures, skip-to-content link (in the shell, for every page).

**Exceptions, and the decision behind each**
- **Icons:** Lucide, not Phosphor, Solar or Iconamoon. Task 28 decision.
- **Background colours:** task 28's theme tokens (`--background`, `--card`), not the skill's list. Task 28 decision; spec "UI shell" sets the theme.
- **Navigation:** the shell's sidebar (task 29), not the skill's floating bar.
- **Hero heading on small screens:** Heading 4 at 390 px, Heading 3 from 640, Heading 2 from 768, Heading 1 from 1024. At 60 px a phone would show one or two words per line.
- **Empty and error states:** the continue row is hidden when there's nothing to continue (approved outline) or storage fails. There's nothing for the visitor to act on.
- **Legal links, meta description, `og:image`, favicon:** not in this task (task 23 and "Not in this task"). `index.html` has an empty placeholder icon (`data:,`), so `/favicon.ico` doesn't 404 until task 23 makes one.

## Results (2026-12-04)
- Lighthouse 13.6.0, headless Edge, mobile, `vite preview` of `/`, three runs: **performance 95, 95, 95; accessibility 100; best practices 100**; SEO 83 (meta description and robots, task 23). No failed accessibility audit.
- To get there:
  - the hero image has a 640 px version with `srcset`, and `index.html` preloads it on `/` only
  - `web/package.json` declares `"sideEffects": ["*.css"]`, so the bundler drops unused re-exports; flat art's project grid and dialogs left the shared chunk
  - the home page's JavaScript on the critical path went from 102 KB to 93 KB gzipped
- Flat art checked again on the production build after the `sideEffects` change: upload, editor, 13 colours, 3D, all three downloads, the colour editor, the slicer select, the project menu, no console errors.

## Not in this task
`robots.txt`, `llms.txt`, meta and canonical tags (task 23, which should be rechecked after this task, since the home page changes what is indexed), legal pages, cookie consent (nothing sets cookies today; recheck if analytics is ever added), and the desktop app.

## Acceptance
- **Approved content** is filled in and the user has approved it.
- `./ci.ps1` passes. Every new `.svelte` file passes the Svelte autofixer with no issues.
- In the built-in browser, with the dev server:
  - `/` shows the approved sections in order.
  - There's one primary call to action above the fold, and it opens flat art.
  - Applet cards come from the registry.
  - No `.wasm` request on the home page.
  - At 390 px: no horizontal scroll, and the primary action is visible on the first screen.
  - The tagline reveal works and is static under reduced motion.
  - Keyboard alone reaches every link, with a visible focus ring.
  - No console errors.
- The skill's quick checklist passes, or each exception is listed in this file with the decision behind it.
- Lighthouse, mobile, on a `vite preview` production build of `/`:
  - performance, accessibility and best practices at 95 or above
  - no failed accessibility audit
