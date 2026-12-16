# 48: Home page for every applet

**Completed:** 2026-12-16 · commit 43aa14c

**Scope:** sitewide (the home page at `/`) · **Depends on:** 30, 32, 38, 45 · **Spec:** [`SPEC.md`](../../../SPEC.md) ("UI shell", "Applets"), [`specs/flat-art.md`](../../../specs/flat-art.md), [`specs/acrylic-flat-to-paint.md`](../../../specs/acrylic-flat-to-paint.md); skill [`landing-page-design`](../../skills/landing-page-design/SKILL.md)

## Goal
The app was renamed StepStudio (2026-12-03) to be an umbrella for several applets, but the home page (task 30) is still flat art's landing page. Its hero, primary action ("Open flat art"), benefits, steps, proof, tagline and FAQ are all about flat art, and acrylic flat to paint only shows up as one card in "Applets". Now that acrylic is being deployed, make `/` StepStudio's page. It says what the whole studio does, shows what each applet makes, and gets the visitor into the right applet. Asked by the user, 2026-12-14.

The centrepiece is a **"What can you make?"** section, modelled on the one on tileforgestudio.com (user, 2026-12-14). Take only that section's pattern; the rest of that site doesn't apply.

## What's flat art only today
Every one of these lives in [`web/src/modules/home/`](../../../web/src/modules/home/). [`content.ts`](../../../web/src/modules/home/content.ts) holds all the copy.
- **Hero:** the headline and subheadline describe only flat art ("Turn flat colour art into STEP files you can edit"). The visual is Dragonite's flat-art model (task 32).
- **Primary action:** `PRIMARY_ACTION` is "Open flat art", which is used by the hero and the final call to action.
- **Benefits:** three of the five are flat-art features: one part per colour, every colour counts, the colour editor.
- **Tagline reveal, How it works, Proof:** flat art's flow and Dragonite's before and after.
- **FAQ:** answers about colour counts, slicer extruders and SVG refusals are flat art's. Acrylic accepts any colours, refuses gaps and prints in black and white only, so a visitor would be misled.
- **Applets:** a registry-driven list of cards (name, one line, icon). It works, but it lists tools. It doesn't show what they make.

Outside the home module, the only flat-art copy a visitor sees on `/` is the hero preload in [`web/index.html`](../../../web/index.html). The SEO title and meta description belong to task 23, which still has task 30's flat-art wording to work from (see **Hand-offs**).

## The pattern to adapt: "What can you make?"
This is what tileforgestudio.com does, checked on 2026-12-14. Its hover states, column count and spacing could not be checked.
- The hero has a secondary link, "See what you can make ↓", that jumps to the section.
- The section has a short heading, then one sentence listing the kinds of things a visitor can make.
- **One card per thing you make, not per tool.** Each card has:
  - a picture of the real output, with a short overlay tag in small caps, dot separated (what it is · what it's made with)
  - a bold title naming the outcome
  - one or two lines of description
  - a call to action that opens the tool on that example ("Try … →")
- One or two cards are **featured**: larger, with a few fact chips or a before and after.

**How StepStudio adapts it:**
- **Place:** right after the hero. On an umbrella page, choosing an applet is the main job, so the section comes before any per-applet detail.
- **Cards describe outcomes** (for example "Multicolour coasters and badges", "Plaques to paint by hand"). Each card points at **one applet**, which may have more than one card.
  - The tag names the applet and its outputs (for example "Flat art · STEP, 3MF, SVG", "Acrylic flat to paint · STEP, 3MF").
  - The call to action opens that applet ("Make one in Flat art →").
  - Opening an applet on a preset example is not in scope. That needs an applet change, so it would be its own task.
- **Pictures are real output,** rendered by the real pipeline the way task 30 made Dragonite's. They're labelled as renders, never as prints, unless the user supplies photos of real prints.
- **Fact chips** carry only facts counted from real output (task 30's "13 colours" rule). Never invented numbers, testimonials or logos (skill B8).
- **Data, not markup:** cards live in `content.ts`, each with an `appletId: AppletId`. The applet's name and path come from the registry ([`web/src/modules/applets/registry.ts`](../../../web/src/modules/applets/registry.ts)), never retyped. A unit test checks that every card points at a `ready` applet and that every `ready` applet has at least one card. Adding an applet then means adding cards to `content.ts`, with no component changes.
- **Applets section:** "What can you make?" replaces the current card list and is built as the page's main call to action, not a directory. "Continue where you left off" is removed (user, 2026-12-15): each applet's page keeps its own Recent projects list.

## Content is decided with the user first
Same process as task 30. Nothing is built until steps 1 and 2 are approved, and answers already given in task 30 are restated, not asked again.

### 1. Intake (skill A1)
Ask in one batch, with a recommended answer for each:
- **Positioning:** `SPEC.md` "UI shell" says editable STEP files are the headline output and 3MF comes second. Both applets export STEP and 3MF. Does the umbrella headline keep STEP first ("Art in, editable STEP out" across applets), or lead with the range of things to make? *Recommend keeping STEP first in the subheadline, with the headline about turning 2D art into printable, editable models.*
- **Primary action:** with two applets, "Open flat art" no longer fits. Options:
  - "Choose what to make", which scrolls to "What can you make?" (a conversion still means opening an applet)
  - one button per applet in the hero (this breaks the skill's one-primary-action rule)
  - keep flat art as the default
  - *Recommend the first.*
- **Hero visual:** keep Dragonite's live model from task 32, show one model from each applet, or something else? *Recommend keeping task 32's live model for now (it's already fast and tuned) and letting the cards show the range. Revisit when the user supplies original art (task 30's "Later step").*
- **Acrylic art for its cards:** the fixtures in `fixtures/acrylic/` are test shapes, not showcase art. *Recommend the user supplies one or two pieces of line art, or approves a stand-in the way Dragonite was approved. Until then, the acrylic card uses the best real render available and is marked as a placeholder in this file.*
- **Cards per applet:** which outcomes does each applet get? *Guesses for the user to correct:*
  - flat art: multicolour coasters, signs and badges
  - acrylic: plaques or coasters to paint with acrylic markers
- **Applets marked `soon`:** show a "More applets coming" card, or nothing? *Recommend nothing: no claims about unbuilt work.*
- **Acrylic's maturity:** the `SPEC.md` "Applets" table still lists acrylic as "Exploratory; design not settled", but its SVG path is built and being deployed. Should the home page present it like flat art, or with a "new" or "beta" tag? Updating the spec table is the user's call. This task never edits it.
- **The rest of the page:** keep the benefits, how it works, proof, tagline and FAQ as studio-wide sections with per-applet detail moved into the cards and the FAQ, or trim the page to hero, "What can you make?", continue, FAQ and final call to action? *Recommend keeping them, rewritten as studio-wide.*

### 2. Proposal (skill "Output format")
Write it into this file under **Approved content** and get the user's yes before building:
1. page outline
2. hero copy: headline, subheadline, call to action, proof line
3. the "What can you make?" heading, its one sentence, and every card (title, tag, description, call to action, picture, featured or not)
4. three to five studio-wide benefits, true for every ready applet, or marked with the applet they apply to
5. how it works, in three applet-neutral steps (for example: pick what to make → upload your SVG → download STEP and 3MF)
6. proof: a before and after per applet, or one per featured card
7. FAQ: six to twelve questions. Shared answers come from `SPEC.md`; per-applet answers name the applet and come from its spec. Acrylic's answers cover only what's built (the SVG path). Its image input (tasks 40–44) isn't built, so it isn't mentioned.
8. tagline reveal (B11), rewritten for the studio
9. SEO: the new title and meta description, for task 23
10. layout type (A to D) and why

## Intake answers (user, 2026-12-15)
- **Primary action:** "Choose what to make", which scrolls to "What can you make?". A conversion is still opening an applet from a card.
- **Hero visual:** keep task 32's live Dragonite model for now. What the umbrella hero should be is decided in its own task, [49](../49-define-the-home-hero.md).
- **Acrylic art:** the user supplied it: `Zelda Stained Glass.svg` (2026-12-15) is acrylic's showpiece. It's a stained glass Zelda in many near identical colours, so acrylic's pre-screen sorts them into lines and base. Like Dragonite, it's a stand-in character from someone else's game, approved by the user.
- **The rest of the page:** "Continue where you left off" is removed. The applets section becomes a real call to action, not a list of tools. The other sections stay, rewritten for the whole studio.
- **Restated from task 30, not asked again:** one audience (makers who model in CAD and print in several colours), a technical and plain voice, a free open beta with no desktop or price claims, traffic from search and maker communities (so the page is indexed), the sidebar's "S" mark as the logo.
- **Assumed, not asked** (change any of them when approving):
  - **Positioning:** the headline is about turning SVG art into models you can edit and print. The subheadline names STEP first and 3MF second (`SPEC.md` "UI shell").
  - **One card per applet** for now. Adding a second outcome for an applet later is a change to `content.ts` only.
  - **Applets marked `soon`:** no card. No claims about unbuilt work.

## Approved content
**Status: approved by the user, 2026-12-15,** with acrylic's "New" badge kept and one card per applet. Every claim cites `SPEC.md`, `specs/flat-art.md` or `specs/acrylic-flat-to-paint.md`.

### 1. Page outline
1. **Hero:** headline, subheadline, "Choose what to make ↓", proof line; task 32's live Dragonite model beside the text (unchanged).
2. **What can you make?** (`id="make"`), right after the hero, built as the page's main call to action: a heading, one sentence, then one large card per applet. Each card shows its proof (the SVG it started from beside the model it made), fact chips, and a full width primary button that opens the applet. This replaces task 30's separate **Proof** section, so the proof sits beside the claim (skill A4).
3. **Benefits:** four cards, true for every ready applet.
4. **Tagline reveal** (B11).
5. **How it works:** three applet neutral steps.
6. **FAQ:** eleven questions.
7. **Final call to action:** the heading "Pick what to make" and one button per applet, then the proof line.

Gone: task 30's **Proof** section (folded into the cards), the **Applets** card list and **Continue where you left off**.

### 2. Hero copy
- **Headline** (two lines): "Turn SVG art into models / you can edit and print". *Approved as "Turn SVG art into / models you can edit and print"; the break moved at build time because "models you can edit and print" is 957 px at Heading 1, too wide for the 680 px column. Same words.*
- **Subheadline:** "Get a STEP with real curves for Fusion or Onshape, plus a 3MF ready for PrusaSlicer or Bambu Studio. Print it in full colour, or in black and white to paint by hand."
- **Call to action:** "Choose what to make ↓" (scrolls to `#make`; instant under reduced motion)
- **Proof line:** "Free open beta · No account · Nothing leaves your browser" (unchanged)

Sources: both applet specs' **Outputs** (STEP and both 3MF formats; flat art "Scope and constraints" for Fusion and Onshape, curves kept per **SVG import**); acrylic **Goal** (black and white, painted by hand); `SPEC.md` "Open beta", "Rules for every applet".

### 3. What can you make?
- **Heading:** "What can you make?"
- **Sentence:** "Multicolour coasters, signs and badges, or plaques you colour in by hand. Pick one and open the applet that makes it."
- **Card 1, Flat art**
  - **Title:** "Multicolour coasters, signs and badges"
  - **Tag:** "Flat art · STEP, 3MF, SVG"
  - **Description:** "Every colour in your SVG becomes its own part on its own extruder, ready for an AMS or MMU. Resize or cut the STEP in CAD first if you like."
  - **Chips** (counted from flat art's output for Dragonite, 2026-12-04): "13 colours", "13 parts"
  - **Pictures:** Dragonite's SVG and its 3D model (task 30's files, reused), labelled "Your SVG" and "3D render"
  - **Button:** "Make one in Flat art →" (registry path `/flat-art`)
- **Card 2, Acrylic flat to paint**
  - **Title:** "Plaques to paint with acrylic markers"
  - **Tag:** "Acrylic flat to paint · STEP, 3MF", plus a "New" badge (see question below)
  - **Description:** "Raised black lines on a white base wall off every area, so the paint stays inside the lines. Any colours go in; it always prints in two."
  - **Chips:** "2 parts: base and lines", "One filament change" (acrylic **Outputs** and **Expected strengths**; the part count is checked against the real output when rendered)
  - **Pictures:** the Zelda stained glass SVG and its 3D model, rendered by acrylic, labelled "Your SVG" and "3D render"
  - **Button:** "Make one in Acrylic flat to paint →" (registry path `/acrylic-flat-to-paint`)
- Names and paths come from the registry, never retyped.

### 4. Benefits
1. **Edit it in CAD.** The STEP keeps your art's curves, so you can resize, cut or extrude it in Fusion or Onshape.
2. **Ready for your slicer.** The 3MF opens with each colour as its own part on its own extruder. Pick PrusaSlicer, or Bambu Studio and Orca, when you download.
3. **Your size, your layers.** Set the print size in millimetres and the base and layer heights. The proportions follow your art.
4. **Private by default.** Everything runs in your browser. Nothing is uploaded, and projects save on your device as you work.

Sources: both applet specs' **Outputs** and **Controls**; master "Rules for every applet", "Saved projects". Task 30's "One part per colour" and "Every colour counts" move into flat art's card and FAQ.

### 5. How it works
1. **Pick what to make.** Full colour parts, or black lines to paint. Each applet says what art it takes before you upload.
2. **Upload your SVG.** Export it from Affinity, Illustrator or Inkscape, then set the print size and layer heights and check the 3D preview.
3. **Download.** STEP for CAD and 3MF for your slicer. Flat art also gives you its colour SVG.

### 6. FAQ
1. **Is StepStudio free?** Yes. It's in open beta, and every applet is free to use with no limits.
2. **Do I need an account?** No. There's no server: your files never leave your browser, and projects save on this device.
3. **Where are my projects saved?** In your browser's storage, automatically, as you work. Each applet keeps its own list. Clearing this site's data deletes them.
4. **Which applet should I use?** Flat art if you want each colour printed in its own filament. Acrylic flat to paint if you want to print in black and white and colour it by hand with acrylic markers.
5. **I only have a PNG or JPG. What now?** Trace it into an SVG first: in Affinity (free), use Vector → Image Trace; in Inkscape, use Path → Trace Bitmap.
6. **Which CAD apps open the STEP?** It's built to open cleanly in Fusion, and should open in Onshape too.
7. **Which slicers does the 3MF work with?** PrusaSlicer, and Bambu Studio and Orca slicers. You pick the format when you download.
8. **How many colours can my art have in Flat art?** As many as it shows. Each colour becomes one filament slot, and you can lower the count to merge similar colours.
9. **What art works in Acrylic flat to paint?** Line art whose lines close into an outline. Any colours are fine: you sort each one into lines or base, and the print is always black lines on a white base.
10. **Why was my SVG refused?** Text, gradients, patterns, embedded images, masks, filters and partial transparency aren't supported, and the message says which one it found. Convert text to paths before exporting. Acrylic flat to paint also refuses lines that leave a gap to the outside, and shows where each gap is.
11. **How big can I print?** In Flat art the longest side can be 20 to 300 mm. In Acrylic flat to paint it starts at 20 mm, with no upper limit. The other side follows your art's proportions.

Sources: master "Open beta", "Rules for every applet", "Saved projects"; flat art "Scope and constraints", "SVG input" and its size control; acrylic **Inputs**, **From an SVG** (colours, gaps), **Controls** (size). Acrylic's image input (tasks 40–44) isn't built, so it isn't mentioned.

### 7. Tagline reveal (B11)
"Your art goes in. / A model you can keep editing comes out."

### 8. SEO and AEO (hand to task 23)
- **Index** the home page, as before.
- **Title:** "StepStudio: SVG art to editable STEP and 3MF files"
- **Meta description:** "Turn SVG art into a STEP you can edit in Fusion or Onshape and a 3MF for your slicer: multicolour parts, or raised lines to paint by hand. Free, in your browser."

### 9. Layout
**A, classic hero plus sections,** with the choice placed straight under the hero. Visitors still come from search and maker communities with mixed intent, and on an umbrella page choosing an applet is the main job.

### Visual decisions that override the skill
- **Colours, icons, navigation:** task 30's exceptions stand (task 28's theme tokens, Lucide, the shell's sidebar).
- **Final call to action:** one button per applet instead of a copy of the hero's button. Scrolling back up from the bottom of the page would be a poor last step, and the skill's one primary action rule is about the first screen, where there's still only one.

## Build notes (2026-12-15)
- **Components:** `WhatYouCanMakeSection.svelte` (the section, cards resolved against the registry) and `OutcomeCard.svelte` (one card) replace `AppletsSection.svelte`; `ProofSection.svelte`, `recent-work.svelte.ts` and `utils/latest-projects.ts` are gone. `ProofLine.svelte` holds the proof line shared by the hero and the final call to action, and `utils/button.ts` the primary button's classes shared by the hero, the cards and the final call to action.
- **Primary action:** an anchor to `#make-heading`. With script it scrolls there (instant under reduced motion) and moves focus to the heading, so the next Tab reaches the first card.
- **Hero headline:** set with `tracking-tight`. The longer line is 708 px at Heading 1 without it and 672 px with it, inside the 680 px column. The break moved, as noted under **Hero copy**.
- **Live hero model:** `HeroModel.svelte` now also waits until the still has been painted (decoded, then two animation frames). On the new page, `load` fired before the lazily loaded home page painted its hero, so the 520 kB model download ran ahead of the page's largest paint and Lighthouse put LCP at 5.7 s. With the wait it's 2.3 to 3.0 s.
- **Acrylic's pictures** (Zelda): the user's `Zelda Stained Glass.svg`, kept locally as `fixtures/showcase/zelda-stained-glass.svg`. It isn't tracked, because `.gitignore` tracks only the listed fixture folders; tracking it is the user's call.
  - **Model:** opened in acrylic at a 1600×1000 viewport with the brightness cutoff at **0.20**, so the black leading (and the darkest navy and olive shading) are lines and every coloured pane is base. Line height 1 mm, base 1 mm, 145.4 × 200 mm. The 3D canvas was copied in the same task as a camera nudge, so the frame was still in the buffer, laid over the 3D tab's own radial gradient, cropped to 1316 × 1045 around the model and encoded as WebP at 0.86: `zelda-model.webp` (992 × 788) and `zelda-model-640.webp` (640 × 508), the same sizes as Dragonite's.
  - **SVG:** rendered from the file with sharp (librsvg) and encoded as WebP at 0.8: `zelda-svg.webp` (450 × 616) and `zelda-svg-300.webp` (300 × 411).
- **Flat art's pictures:** Dragonite's model files are reused. Its inset adds `dragonite-svg-300.webp` (from the 720 px file); the 720 px `dragonite-svg.webp` is removed, since nothing uses it now.
- **Benefits grid:** two columns, so four cards make a square instead of leaving one alone in a third row.
- **Footer (user, 2026-12-16):** the page ended in the final call to action's 96 px of bottom padding, with nothing below it. That padding is down to 64 px, and `HomeFooter.svelte` now ends the page. Its layout follows the user's reference, tileforgestudio.com: a brand column (the sidebar's "S" mark, a one line summary, the privacy note), a **Make** column linking every ready applet from the registry, and a **Support** column with the support email. Below them is a bar with the copyright notice (the year read when the page loads) and "Free open beta". There are no legal pages yet, so there's no legal column. The support email is the user's personal address until StepStudio has its own (set by the user, 2026-12-16). Copy lives in `FOOTER` in `content.ts` and is covered by the no-hyphens test. Social links will join the footer in task 50, once the accounts exist.
- **Text styles:** `caption-3` and `caption-5` were used but never defined in `text-styles.css`, so the card tags and the "New" badge fell back to 16 px. Both are added there now, from the skill's table (12 px, semibold and regular).

## Results (2026-12-15)
- `./ci.ps1` passes: Rust format, lint and tests, web build, web lint, and web tests (258).
- The Svelte autofixer reports no issues on every new or changed `.svelte` file.
- **In the built-in browser, with the dev server:**
  - `/` shows hero, "What can you make?", benefits, tagline, how it works, FAQ and the final call to action, in that order.
  - "Choose what to make" lands on the section heading and moves focus to it; the next Tab reaches "Make one in Flat art", with a visible focus ring.
  - Card links go to `/flat-art` and `/acrylic-flat-to-paint`, with names from the registry. Clicking acrylic's card opens the applet.
  - No "Continue where you left off", no `.wasm` request on `/`, card images are `loading="lazy"`, and there are no console errors.
  - At 390 px: no horizontal scroll, the primary action's bottom edge at 413 px of 844, and the cards in one column.
- **Lighthouse 13.6.0, headless Edge, mobile, `vite preview` of `/`:**
  - Accessibility 100, best practices 100, no failed accessibility audit, CLS 0.002 or 0.
  - JavaScript before the live model: 105.0 kB transferred, against 104.5 kB for `master` measured the same way.
  - **Performance 81, 86, 80: below the 95 target.** On the same machine that hour, a local build of `master` scored 86, 82, 83, and the deployed `master` (flatartmaker.pages.dev) scored 96. The machine was slower than when task 32 measured 97; FCP was 2.0 to 2.2 s and TBT around 450 ms on both builds. This needs measuring again on a quiet machine, or on a preview deployment, before the task can close.
- **Lighthouse on production (2026-12-16),** the same setup against `https://flatartmaker.pages.dev/` after releasing `43aa14c`:
  - Performance **93, 97, 96**, LCP 1.7 to 1.9 s, CLS 0 or 0.002. Accessibility 100, best practices 100, no failed accessibility audit, no `.wasm` on `/`.
  - One run is below 95, and these runs are on production rather than `vite preview`. Critical JavaScript stays at the 105.0 kB transferred measured above (master: 104.5 kB). The user had the task closed on these results (2026-12-16).
- `./ci.ps1` passed in full again before the release, footer included.

### Quick checklist exceptions
- **Icons:** Lucide, not Phosphor, Solar or Iconamoon (task 28).
- **Colours and navigation:** task 28's theme tokens and task 29's sidebar (task 30's exceptions).
- **Final call to action:** one button per applet, not a copy of the hero's (see **Visual decisions that override the skill**).
- **Risk reversal:** the proof line (free open beta, no account, nothing leaves your browser), as in task 30. There's no trial or guarantee to offer.
- **B10 items** (legal links, 404, favicon, meta tags) stay with task 23 and later tasks, as in task 30.

## Build (after approval)
- **Module:** stay inside `home`. Replace `AppletsSection.svelte` with a `WhatYouCanMakeSection.svelte` and a card component. Rewrite `content.ts` and adapt the section components. One component per section, as in task 30.
- **Primary action:** `PRIMARY_ACTION` stops naming flat art. If it becomes an in-page link, it's an anchor to the section's `id`, with smooth scrolling that is instant under `prefers-reduced-motion`.
- **Card pictures:** WebP with `srcset` (two widths), set width and height (no layout shift), `loading="lazy"` (they sit below the fold), and alt text that describes the output. Record in this file how each was made, as task 30 did for Dragonite.
- **Hero:** if it changes, update the preload in `web/index.html`. If it keeps task 32's live model, nothing changes there.
- **Visual rules:** the skill's Part B, with task 30's recorded exceptions (task 28's theme tokens, Lucide, the shell's sidebar). No hyphens in copy: `home.test.ts` already checks `content.ts`.
- **Truth:** every claim traces to `SPEC.md` or an applet spec. Nothing about the desktop app, prices, unbuilt applets or unbuilt features.
- **Scope:** only the `home` module, `web/index.html` (preload only) and `web/public/home/`. An applet page or the registry's shape needs changing only for work like presets or a new registry field. If that comes up, stop and make it its own task. Rewording a registry `description` is fine if the user approves it.

## Hand-offs
- **Task 23 (SEO):** record the approved title and meta description here and add a line to task 23 pointing at them. Task 30's flat-art wording is replaced. Task 23 decides on FAQ schema, as before.
- **Task 30's "Later step"** (swapping Dragonite for original art) still applies to the hero. Add the acrylic card pictures to that note's list of files.
- **Task 49 (the hero):** this task keeps the hero's visual as it is. Task 49 decides what the umbrella hero should be.
- **Task 50 (social links):** the footer's social media links, blocked until the accounts exist.

## Not in this task
- Opening an applet on a preset example from a card.
- Applet pages, the sidebar, routing and the registry's shape.
- `robots.txt`, `llms.txt`, meta tags and the favicon (task 23).
- Any edit to `SPEC.md` or `specs/`.
- The desktop app and pricing.

## Acceptance
- **Approved content** is filled in and the user has approved it.
- `./ci.ps1` passes. Every new or changed `.svelte` file passes the Svelte autofixer with no issues.
- Unit tests: every "What can you make?" card points at a `ready` applet, and every `ready` applet has at least one card. No hyphens in `content.ts`.
- No flat-art-only copy is left outside flat art's own cards and FAQ answers. The hero, primary action, benefits, steps and tagline hold for every ready applet.
- In the built-in browser, with the dev server:
  - `/` shows the approved sections in order, with "What can you make?" right after the hero.
  - The primary action does what was approved (if it's a scroll, it lands on the section heading, and it's instant under reduced motion).
  - Every card's call to action opens its applet. Card names and paths match the registry.
  - "Continue where you left off" is gone, along with the home module's code that read the latest projects.
  - No `.wasm` request on `/`. Card pictures load lazily, and the page has no layout shift.
  - At 390 px: no horizontal scroll, the primary action on the first screen, and the cards in one column.
  - Keyboard alone reaches every link, with a visible focus ring. No console errors.
- The skill's quick checklist passes, or each exception is listed in this file with the decision behind it.
- Lighthouse, mobile, on a `vite preview` build of `/`, three runs:
  - performance 95 or above, accessibility 100, best practices 100
  - no failed accessibility audit
  - JavaScript on the critical path no larger than task 32's 93 kB gzipped
