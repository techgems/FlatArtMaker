# 30: Home page

**Scope:** sitewide (the home page at `/`) · **Depends on:** 29 · **Spec:** [`SPEC.md`](../../SPEC.md) ("UI shell"); skill [`landing-page-design`](../skills/landing-page-design/SKILL.md)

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

## Build (after approval)
- **Module:** a `home` module (`src/modules/home/`), lazy-loaded through 29's registry and routes like an applet page. It loads no engine and no WASM.
- **Section by section** in the skill's order (A6): hero, benefits, how it works, proof, FAQ, final call to action. Include the skill's tagline reveal (B11), with a `prefers-reduced-motion` fallback. Each section is its own component.
- **Applets:** a card per `ready` applet, read from 29's registry (name, one line, icon, link), never hard-coded. If the user chose "both" in intake, add one "continue" row per applet with its most recent project, read through `ProjectStore`.
- **Visual rules:** follow the skill's Part B, except where `SPEC.md` "UI shell" or task 28's answers differ (the orange and cyan theme, the font, the icon set). Spec and user decisions win.
- **Hero visual:** a real screenshot or render of flat art's output (Dragonite in the 3D tab, or the STEP in CAD), exported as an optimised image in `web/public/` with alt text. No stock art.
- **Truth:** every claim traces to `SPEC.md` or `specs/flat-art.md`. Nothing about the desktop app, prices or other applets unless intake approved it.
- **Ship items from skill B10 that belong here:** the skip-to-content link, alt text, semantic sections and a check at 390 px. The `<title>`, meta description, `og:image` and favicon go to 23 unless the user folds them in.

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
