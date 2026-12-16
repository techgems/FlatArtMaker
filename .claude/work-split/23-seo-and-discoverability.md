# 23: SEO and discoverability

**Depends on:** 20 · **Spec:** Stack (Hosting), Milestones 5

## Goal
Make the deployed site easy for search engines and LLM tools to find and describe, and fix the Lighthouse findings that task 20 left open.

## Findings from task 20
Lighthouse 13.6.0, mobile, on the production start page (2026-11-24): accessibility 98, SEO 82.
- **No `<main>` landmark.** Screen readers have no main region to jump to.
  - [`App.svelte`](../../web/src/App.svelte) has a `<main class="workspace">`, but only when a project is open. The start screen (`.start`) and the loading message sit outside any `<main>`.
- **No meta description.** Search results use it as the summary text. [`web/index.html`](../../web/index.html) has only a `<title>`.
- **No `/robots.txt`.**
  - Pages serves `index.html` for any path it has no file for, because `dist/` has no `404.html`.
  - Lighthouse reads that HTML as a robots file and counts each line as an error. That is where its "13 errors" come from.

## Decisions
- **Crawlers, AI crawlers included, may index everything.** The site is one public page with no private paths. `llms.txt` exists to invite LLM tools in, so blocking them would contradict it.
- **Absolute URLs use the production address,** `https://flatartmaker.pages.dev/`. If a custom domain is added later, update `robots.txt`, `llms.txt` and the canonical link together.
- **Content comes from the specs:** `SPEC.md` and [`specs/flat-art.md`](../../specs/flat-art.md). Nothing in `llms.txt` or the description may claim more than they do.
- **Home page title and meta description:** use the ones approved in [task 48](done/48-home-page-for-every-applet.md) ("Approved content", section 8, 2026-12-15). They cover every applet and replace task 30's flat-art wording. Since the home page now describes both applets, `llms.txt` should too, from [`specs/acrylic-flat-to-paint.md`](../../specs/acrylic-flat-to-paint.md) as well.
  - The site has one applet today. When more are added, `llms.txt` and the description need updating.

## Deliverables
- **`web/public/robots.txt`.** Vite copies it into `dist/`.
  ```
  User-agent: *
  Allow: /
  ```
- **`web/public/llms.txt`,** in the [llms.txt format](https://llmstxt.org/): an H1 with the name, a one-line blockquote summary, then short sections. It covers:
  - what the app does: a finished colour SVG in; a colour-separated, flat-backed model for multi-material printing out
  - inputs: SVG only (since task 26). An image has to be vectorised first, for example with Affinity's Image Trace or Inkscape's Trace Bitmap. Flat, vector-like art only, no gradients
  - outputs: a 3MF for PrusaSlicer, or for Bambu Studio and Orca-based slicers; a STEP for CAD; the colour SVG
  - colours: every colour of the SVG by default; the colour count can merge the most similar ones, down to 1
  - privacy: everything runs in the browser; nothing is uploaded; projects are saved in the browser
  - a link to the app at the production address
- **`web/index.html`:**
  - `<meta name="description">`, 150 characters or fewer. Proposed: *"Turn flat-colour, logo-style art into a colour-separated 3MF for multi-material 3D printing, plus STEP and SVG. Runs in your browser; nothing is uploaded."*
  - `<link rel="canonical" href="https://flatartmaker.pages.dev/">`, so preview addresses don't compete with production.
- **`web/src/App.svelte`:** exactly one `<main>` in every phase: start screen, loading and workspace.
  - Keep the header and the notices outside it.
  - Don't change the layout or the existing `aria-label`s. Follow the Svelte rules in `.claude/CLAUDE.md` (skills, autofixer).
- **Keep `_headers` as it is.** Pages serves `.txt` files as `text/plain` with its default caching, so each deploy shows up at once.

## Not in this task
A sitemap, Open Graph or Twitter cards, a social preview image, structured data (JSON-LD) and a custom domain. Each is its own task if wanted.

## Acceptance
- `./ci.ps1` passes. `web/dist/` contains `robots.txt` and `llms.txt`.
- The start screen, the loading message and an open project each have exactly one `<main>` (checked in the built-in browser).
- On a deployment (ask: preview or production):
  - `curl -I` on `/robots.txt` and `/llms.txt` returns `200` with `Content-Type: text/plain`, and the bodies match the files in `web/public/`.
  - A preview deployment answers with `X-Robots-Tag: noindex` (Pages adds it to previews); production does not.
- Lighthouse, mobile, on the deployed start page:
  - `landmark-one-main`, `meta-description` and `robots-txt` pass.
  - SEO and accessibility report no failed audits. Performance and best practices stay at 100.
- The README's "Deploying" section, if it lists what `dist/` holds, mentions the two new files.
