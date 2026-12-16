# Work split

Each file is one self-contained task, derived from `SPEC.md` and the applet specs in `specs/`. Tasks 01–26 and 31 are flat-art applet work ([specs/flat-art.md](../../specs/flat-art.md)), except 20 (deploy), 23 (SEO), 27 (crate rename), 28 (shadcn and theme), 29 (app shell), 30 (home page) and 32 (live model on the home page), which are for the whole site. Tasks 33–45 are acrylic-applet work ([specs/acrylic-flat-to-paint.md](../../specs/acrylic-flat-to-paint.md)): 33–38 and 45 the hand-made SVG path, 40–44 the image path, which the user wants only after the SVG path is polished (2026-12-03). Numbers **35 and 39** are unused: they held a thin-line check and its warning, dropped on 2026-12-08 at the user's direction and never implemented. Task 47 is acrylic SVG-path work too: it refuses an SVG whose lines don't close into an outline (set by the user, 2026-12-10; wide breaks added 2026-12-11). Task 46 is sitewide, and comes first: it makes the pipeline crate hold one named pipeline per applet. Task 48 is sitewide too: it turns the home page from flat art's page into StepStudio's, with a "What can you make?" section covering every applet (set by the user, 2026-12-14). Task 49 follows it: deciding what the home page hero shows now that it serves every applet (set by the user, 2026-12-15). Task 50 also follows it: social media links in the home page footer, blocked until the accounts exist (set by the user, 2026-12-16). Task 51 is acrylic SVG-path work: a slicer-ready 3MF with ironing on the base's top layers, blocked until the user provides example files (set by the user, 2026-12-16). Tasks 52–54 are acrylic SVG-path work too: the **upside-down version**, where the base and the lines print apart, upside down on two plates, and the lines are pressed into pockets in the painted base and glued (set by the user, 2026-12-16). 52 writes the spec, 53 builds the engine side and waits on the user's example slicer files, 54 the UI, which waits on the user's artwork. Rules:
- **One task at a time.** A task is done when every item under **Acceptance** passes.
- **Each task has its own commit (or PR).** When it's done, close it as `.claude/CLAUDE.md` describes: move the file to `done/`, then record the date and commit here and in the file.
- If a task needs a spec change, stop and ask the user. `SPEC.md` and `specs/` are never edited silently.

## Order and dependencies

| # | Task | Depends on | Spec milestone | Completed |
|---|---|---|---|---|
| - [x] 01 | [Toolchain, build and tooling](done/01-toolchain-and-build.md) | – | setup | 2026-11-09 · 2573bb7 |
| - [x] 02 | [Slicer 3MF test](done/02-slicer-spike.md) | 01 | 0 | 2026-11-09 · 95c7a3a |
| - [x] 03 | [STEP test](done/03-step-spike.md) | 01 | 0 | 2026-11-09 · 95c7a3a |
| - [x] 04 | [Domain types and ports](done/04-domain-and-ports.md) | 01 | 1 | 2026-11-09 · 95c7a3a |
| - [x] 05 | [Colour detection adapter](done/05-colour-detection.md) | 04 | 1 | 2026-11-09 · 2b9ef33 |
| - [x] 06 | [Colour mapping and edit log](done/06-colour-mapping.md) | 04, 05 | 1 | 2026-11-10 · 8a2c5a3 |
| - [x] 07 | [Raster stages](done/07-raster-stages.md) | 04 | 1 | 2026-11-10 · 2a50404 |
| - [x] 08 | [Border tracer](done/08-border-tracer.md) | 04, 09 | 1 | 2026-11-10 · a5a3c65 |
| - [x] 09 | [Curve fitting adapter](done/09-curve-fitting.md) | 04 | 1 | 2026-11-10 · a5a3c65 |
| - [x] 10 | [Mesh builder](done/10-mesh-builder.md) | 04, 08 | 1 | 2026-11-11 · c0a55ad |
| - [x] 11 | [SVG exporter](done/11-export-svg.md) | 08 | 1 | 2026-11-11 · c0a55ad |
| - [x] 12 | [3MF exporter](done/12-export-3mf.md) | 02, 10 | 1 | 2026-11-11 · c0a55ad |
| - [x] 13 | [CLI and golden tests](done/13-cli-and-golden-tests.md) | 05–12 | 1 | 2026-11-11 · c0a55ad |
| - [x] 14 | [WASM engine API](done/14-wasm-engine-api.md) | 13 | 2 | 2026-11-11 · 4cf4b19 |
| - [x] 15 | [UI shell and controls](done/15-ui-shell-and-controls.md) | 14 | 2 | 2026-11-12 · ba322ef |
| - [x] 16 | [Colour-mapping editor](done/16-colour-mapping-editor.md) | 06, 15 | 3 | 2026-11-16 · 182555b |
| - [x] 17 | [3D preview](done/17-3d-preview.md) | 15 | 3 | 2026-11-13 · 86ff1e4 |
| - [x] 18 | [Saved projects](done/18-saved-projects.md) | 06, 15 | 3 | 2026-11-13 · 7ed0bd8 |
| - [x] 19 | [STEP export](done/19-step-export.md) | 03, 08, 14 | 4 | 2026-11-12 · 8d6e5ed |
| - [x] 20 | [Deploy](done/20-deploy.md) | 15 | 5 | 2026-11-24 · ac39c60 |
| - [x] 21 | [Lighter STEP files](done/21-step-size.md) | 19 | 4 | 2026-11-12 · 5336d64 |
| - [x] 22 | [SVG import](done/22-svg-import.md) | 16, 17, 18 | Later (v2) | 2026-11-18 · 1831559 |
| - [ ] 23 | [SEO and discoverability](23-seo-and-discoverability.md) | 20 | 5 | – |
| - [x] 24 | [Preview tabs for SVG projects](done/24-svg-preview-tabs.md) | 22 | Later (v2) | superseded by 26 |
| - [x] 25 | [Bug fixes for traced SVGs](done/25-traced-svg-fixes.md) | 22 | Later (v2) | 2026-11-30 · 740d578 |
| - [x] 26 | [Drop image input (SVG only)](done/26-drop-image-input.md) | 25 | Later (v2) | 2026-12-03 · 30e88c6 |
| - [x] 27 | [Rename the crates to `step-studio-*`](done/27-rename-to-step-studio.md) | 26 | sitewide | 2026-12-03 · 11c50c3 |
| - [x] 28 | [shadcn-svelte and the dark theme](done/28-shadcn-and-theme.md) | 27 | sitewide (UI shell) | 2026-12-03 · aa498d7 |
| - [x] 29 | [App shell, applet sidebar and routing](done/29-app-shell-and-sidebar.md) | 28 | sitewide (UI shell) | 2026-12-04 · ace60e6 |
| - [x] 30 | [Home page](done/30-home-page.md) | 29 | sitewide (UI shell) | 2026-12-04 · 44dd5b1 |
| - [x] 31 | [3D preview backdrop and idle motion](done/31-3d-preview-backdrop.md) | 17, 28 | 3 | 2026-12-05 · e8655e3 |
| - [x] 32 | [Live Dragonite model on the home page](done/32-home-hero-live-model.md) | 30, 31 | sitewide (UI shell) | 2026-12-07 · 272a327 |
| - [x] 46 | [One pipeline per applet: `step-studio-pipelines`](done/46-pipelines-crate-per-applet.md) | – | sitewide (engine layout) | 2026-12-08 · cb09c59 |
| - [x] 33 | [Acrylic: SVG colours to base and lines](done/33-acrylic-fills-to-base-and-art.md) | 26 | acrylic: SVG path | 2026-12-10 · 39bf758 |
| - [x] 47 | [Acrylic: refuse gaps in enclosing lines](done/47-acrylic-gap-check.md) | 33 | acrylic: SVG path | 2026-12-11 · 18f4ab2 |
| - [x] 34 | [Acrylic: base and lines model, 3MF and STEP](done/34-acrylic-two-colour-model-and-exports.md) | 33 | acrylic: SVG path | 2026-12-11 · ba0c3fd |
| - [x] 36 | [Acrylic: pipeline, CLI and WASM engine](done/36-acrylic-engine-wiring.md) | 33, 34, 46, 47 | acrylic: SVG path | 2026-12-11 · ca7bb81 |
| - [x] 37 | [Acrylic: engine client, session and saved projects](done/37-acrylic-session-and-projects.md) | 36 | acrylic: SVG path | 2026-12-11 · f0cbb68 |
| - [x] 38 | [Acrylic: page, upload, controls, previews and downloads](done/38-acrylic-page.md) | 37 | acrylic: SVG path | 2026-12-11 · 3729a9c |
| - [x] 45 | [Acrylic: colour pre-screen and colour warning](done/45-acrylic-colour-prescreen.md) | 33, 37, 38 | acrylic: SVG path | 2026-12-14 · 07bd5a3 |
| - [ ] 51 | [Acrylic: slicer-ready 3MF with ironing (blocked: needs example files)](51-acrylic-slicer-ironing.md) | 34, 36 | acrylic: SVG path | – |
| - [ ] 52 | [Acrylic: spec wording for the upside-down version](52-acrylic-upside-down-spec.md) | 45 | acrylic: SVG path | – |
| - [ ] 53 | [Acrylic: upside-down model, 3MF plates and STEP (blocked: needs example slicer files)](53-acrylic-upside-down-model-and-exports.md) | 52, 34, 36 | acrylic: SVG path | – |
| - [ ] 54 | [Acrylic: upside-down choice and controls in the UI (blocked: needs artwork)](54-acrylic-upside-down-ui.md) | 53, 37, 38, 45 | acrylic: SVG path | – |
| - [x] 48 | [Home page for every applet](done/48-home-page-for-every-applet.md) | 30, 32, 38, 45 | sitewide (home page) | 2026-12-16 · 43aa14c |
| - [ ] 49 | [Define the home page hero for every applet](49-define-the-home-hero.md) | 48 | sitewide (home page) | – |
| - [ ] 50 | [Social media links in the home page footer](50-social-links-in-the-footer.md) | 48 | sitewide (home page) | – |
| - [ ] 40 | [Acrylic: spec wording for the image path](40-acrylic-image-path-spec.md) | 45 | acrylic: image path (later) | – |
| - [ ] 41 | [Acrylic: brightness threshold](41-acrylic-brightness-threshold.md) | 40 | acrylic: image path (later) | – |
| - [ ] 42 | [Acrylic: thicken thin lines](42-acrylic-thicken-thin-lines.md) | 40 | acrylic: image path (later) | – |
| - [ ] 43 | [Acrylic: image pipeline, traced-art SVG and wiring](43-acrylic-image-pipeline.md) | 41, 42, 34, 36 | acrylic: image path (later) | – |
| - [ ] 44 | [Acrylic: image input in the UI](44-acrylic-image-input-ui.md) | 43, 38 | acrylic: image path (later) | – |

## Tasks that can run in parallel

| Once done | These can run in parallel |
|---|---|
| 01 | 02, 03 and 04 |
| 04 | 05, 07 and 09 |
| 15 | 16, 17 and 18 (each touches a different module) |
| 40 | 41 and 42 (different crates) |

## Shared conventions
- **Architecture and style:** `.claude/CLAUDE.md`.
- **Every adapter task** adds its crate to the workspace, implements exactly one port, and runs that port's `testkit` suite.
- **Only these files may change in the wiring:** `step-studio-cli`, `step-studio-wasm*`.
