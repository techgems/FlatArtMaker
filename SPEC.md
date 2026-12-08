# StepStudio: Master specification (draft 4)

The app is called **StepStudio**, named by the user on 2026-12-03. **FlatArtMaker** was its working name. It remains only in the saved-data keys, the Cloudflare Pages project and the repository.

The app is a set of **applets**. Each one turns one kind of input into files for 3D printing and CAD, such as a 3MF for slicers and a STEP for CAD. Everything runs in the browser and the app is hosted as a static site.

**v2 turns StepStudio into a paid desktop app,** and the website becomes a free demo with limits (see **v2: desktop app and web demo**). Until v2 work starts, everything else in this spec describes v1.

## How the specification is organised
- **This file, the master spec,** holds what every applet shares: the constraints, the stack, the architecture and the coding standards.
- **Each applet has its own spec** in `specs/`: its scope, pipeline, UI, saved data and milestones.
- **An applet spec adds to the master and never contradicts it.** A change here applies to every applet.
- **Section references:** code comments and task files cite sections as `SPEC "<section>"`. That means the section of that name in whichever spec holds it now. Most are in the flat-art spec.
- Split from the single spec on 2026-11-24, at the user's direction.

## Applets
| Applet | Spec | Status |
|---|---|---|
| Flat art: a flat-colour SVG to a colour-separated 3MF, STEP and SVG | [specs/flat-art.md](specs/flat-art.md) | v1 built and deployed (milestones 0–5); image input dropped 2026-11-28 |
| Acrylic flat to paint: line art (the user's own SVG, or a black-and-white image) to a white base with raised black lines, painted by hand with acrylic markers after printing. The output is only ever black and white | [specs/acrylic-flat-to-paint.md](specs/acrylic-flat-to-paint.md) | Exploratory; design not settled |

## Rules for every applet
- **No server:** nothing is uploaded and all processing happens on the client.
- **Saved projects are per applet:** each applet has its own project list (see **Saved projects**). Set by the user, 2026-12-03.

## UI shell
How the app presents its applets. It's the same for every applet; each applet's spec covers only its own page. Set by the user, 2026-12-03.
- **Home page:** the app opens on a home page that introduces StepStudio and its applets. Its content and layout are still being refined with the user.
- **Picking an applet:** a compact sidebar lists the applets and switches between them.
- **UI kit:** shadcn-svelte (shadcn for Svelte 5).
- **Theme:** dark, with **orange** as the primary colour and **blue/cyan** as the secondary and contrast colour.
- **Positioning:** editable STEP files for CAD are the headline output; 3MF for slicers comes second.

## Stack
| Layer | Choice |
|---|---|
| Engine | A Cargo workspace of small Rust crates (see **Architecture**). It is pure Rust and also builds natively for tests and a CLI. |
| Bindings | `step-studio-wasm` (main engine) and `step-studio-wasm-step` (STEP only, **loaded only when a STEP download is requested**), built with `wasm-bindgen` and `wasm-pack --target web`. |
| UI | Svelte 5 + TypeScript + Vite, with **no SvelteKit**. The core runs in a Web Worker, wrapped with Comlink. |
| 3D preview | three.js (`OrbitControls`), rendering mesh buffers handed over from WASM. |
| Hosting | Static `dist/` folder on Cloudflare Pages, Netlify or Amplify. In v2 this is the web demo. |
| Desktop (v2) | Tauri v2 wrapping the same `dist/` build, for Windows and macOS (see **v2: desktop app and web demo**). |

**STEP library policy:**
- **`truck` is the primary choice.** The last crates.io release (Sep 2024) has no `truck-assembly`, so `step-studio-step-truck` depends on `ricosjp/truck` through **git, pinned to an exact commit**. That pin is moved deliberately, with the commit and the reason recorded in the changelog.
- **`monstertruck` is the first fallback.** It's a fork of the same code, so most of the adapter carries over. Switch when a bug or missing feature blocks us and `truck` can't fix it, or won't in time.
- **The hand-written writer (`step-studio-step-native`) is the last resort.**
  - **What it is:** a STEP *generator* only, with no parser. It's realistic because of the flat-art applet's permanent geometry limits (solid straight extrusions only). An applet that needs other geometry has to re-check this.
  - **What it writes:** about 17 entity types:
    - geometry: points, directions, axis placements, `LINE`, `B_SPLINE_CURVE_WITH_KNOTS`, `PLANE`, `SURFACE_OF_LINEAR_EXTRUSION`
    - topology: vertices, edges, loops, faces, `CLOSED_SHELL`, `MANIFOLD_SOLID_BREP`
    - a fixed template for units, context and product entries
    - assembly entities for the named colour components
  - **What it must get right:**
    - each edge is shared by exactly two faces, in opposite directions
    - loops run in the right direction, so faces point outward
    - vertices are shared, never duplicated
  - **How it's tested:** the same conformance suite as the other adapters, plus an automated re-read of the output that checks the shells are closed, counts the solids and reads their names.
- **Each switch needs:** its own adapter crate and the same conformance tests, so changing libraries is a one-line change in the wiring.

Every applet's crate table lists its third-party crates. All of their licences are MIT or Apache. GPL and LGPL libraries are banned, which rules out `libimagequant`, `potrace` and `opencascade.js`.

## Architecture
The engine uses a **ports-and-adapters** design.
- **Core:** the *core* defines the data types and, for every job that relies on an outside library or could be done more than one way, an *interface* (a Rust trait).
- **Adapters:** each implementation of an interface lives in its **own crate**. Only that crate depends on its third-party library.
- **Swapping:** replacing a library means writing a new adapter crate and changing one line in the *wiring* (the composition root).

### Interface rules
- **No third-party types cross an interface.** Signatures use only `step-studio-domain` types; adapters convert at their edge.
- **Every interface has a written contract and a conformance suite in `testkit`.**
  - Examples: "faces are closed loops", "triangles cover the polygon exactly once", "export is deterministic for the same input".
  - Every adapter runs that suite in its own tests. A replacement adapter is accepted when it passes the suite.
- **Only the wiring crates (`step-studio-cli`, `step-studio-wasm*`) name concrete adapters.** Everything else receives `Box<dyn Trait>`, through `Pipeline::builder()`. Speed doesn't suffer, because each call does a whole stage of work.
- **Optional adapters sit behind Cargo features.** This lets the WASM build include only what it ships.

### Crates
**Naming:** every crate is named `step-studio-<job>`. Set by the user, 2026-12-03.

**Shared or tied to one applet:**
- **Crates are shared by default.** Every crate in the workspace serves any applet that needs it. Set by the user, 2026-12-03.
  - **Example:** the acrylic applet will use the crates that read and flatten an SVG, and the `truck`-based STEP exporter that builds the extrusions, as flat art does.
- **A crate is tied to one applet only when the user says so,** and that applet's spec says so directly. A tied crate is named `step-studio-<applet>-<job>`, so the name shows it.
- **Dependencies follow from that:** a shared crate never depends on a tied crate, and a tied crate is used only by its own applet's wiring.

**Creating a crate:**
- **The task that creates it says** whether it's shared or tied to an applet, and which one.
- **One job per crate,** following **Architecture**: an adapter implements one interface, and its third-party library stays inside it.
- **Each applet's spec lists the crates it uses** (its crate table), and its wiring names only those.
- **A crate no applet uses yet stays in the workspace,** built and tested by `cargo test --workspace` and clippy, with its crate doc saying why it's kept.
  - **Today:** the tracing, curve-fitting and pixel crates (`step-studio-trace-graph`, `step-studio-fit-*`, and `step-studio-raster` apart from painting), unused since flat art dropped image input (2026-11-28). The acrylic applet's brightness tracing is expected to use them.

### Front end (`web/`)
- **Engine access:** the UI talks to the engine only through a TypeScript `EngineClient` interface. The implementation calls the worker through Comlink, and tests can use a fake.
- **3D preview:** sits behind a `MeshViewer` interface, implemented with three.js.
- **Saved projects:** handled by a `ProjectStore` interface (see **Saved projects**). The first implementation combines `localStorage` and IndexedDB, and tests can use an in-memory fake. v2 adds a second implementation that saves real files on the desktop (see **Desktop projects**).
- **Shared types:** the types passed between Rust and TypeScript (`Settings`, `Palette`, results) are **generated from the Rust types** with `tsify`, so they are defined in one place.
- **Svelte components:**
  - Components only display things; state lives in `.svelte.ts` stores (runes).
  - Components never import WASM or three.js directly.

## Saved projects
How projects are saved is the same for every applet. Each applet's spec adds only what its projects hold beyond this.

Every piece of work is saved automatically as a **project** in the browser, so the user can close the tab and come back to it.

**Per applet:** each applet has its own **Recent projects** list, and a project opens only in the applet that made it. Set by the user, 2026-12-03.

**What every project holds:**

| Field | Contents |
|---|---|
| `id`, `name`, `createdAt`, `updatedAt` | `name` defaults to the uploaded file's name and can be edited |
| **Applet** | which applet the project belongs to, and so which list it's in. Projects saved before this field existed belong to flat art. |
| **Original file** | the uploaded file's bytes, unchanged, plus its MIME type |
| **Settings** | the applet's settings (see **Coding standards**: versioned, migrated) |
| `schemaVersion` | used to migrate older saved projects instead of discarding them |

Derived data (anything recomputed from the file and settings) is **not** stored. Stages are deterministic, so it comes out the same.

**Where it's stored:**
- **Small data** (project list, names, settings, edits) goes in **`localStorage`**, as JSON under a `flatart:` key prefix.
- **The file** goes in **IndexedDB**, as a `Blob`. `localStorage` stores only text and is capped at roughly 5 MB per site, so files don't fit there reliably.
- **Behind an interface:** both stores sit behind the `ProjectStore` interface, so the storage choice can change without touching the UI.

**Behaviour:**
- **Autosave:** about 500 ms after the last change.
- **Project management:** the "Recent projects" list offers rename and delete. Delete asks for confirmation.
- **Storage full:** the user is told and offered "delete old projects". Work in the current tab continues.
- **Storage unavailable** (private windows, blocked storage): the app still works, with a notice that projects won't be kept.
- **Nothing is uploaded:** saved projects never leave the browser.
- **An applet's input no longer supported:** the project stays in its list, marked as no longer supported. Opening it says so and offers to download the original file; delete works as usual. Nothing is deleted automatically. (First case: flat art's image projects, 2026-11-28.)

**v2:** a project can also be saved as, and opened from, a single file (a zip of the original file and JSON), to move projects between devices. This was first proposed on 2026-12-03 and is now part of v2 (see **Desktop projects**).

## v2: desktop app and web demo
Set by the user, 2026-12-03. Not started.

**The product:** StepStudio becomes an app that people buy and download. The website stays, as a free demo of what the app can do, with limits.

### Open beta
Set by the user, 2026-12-03.
- **Until the desktop app goes on sale, the website is a public open beta.** People can test and use it without restrictions.
- **The beta lasts until enough applets are built** to justify selling the desktop app. The demo's limits (see **Web demo limits**) switch on only then.
- **The user decides when that is,** as the applets are built. It isn't a rule to work out ahead of time, so agents never end the beta or switch the limits on by themselves.
- **During the beta,** the web build has every applet and no project caps.

### Editions
There is one codebase and two builds, called **editions**.

| | Web demo | Desktop |
|---|---|---|
| Delivery | the static site (see **Stack**, Hosting) | a signed installer for Windows and macOS |
| Engine | WASM in a Web Worker | the same WASM build, in Tauri's webview |
| Saved projects | browser storage (`localStorage` and IndexedDB) | real files (see **Desktop projects**) |
| Projects per applet | capped per applet by a build setting; no cap during the open beta | no cap |
| Applets | each applet's spec says whether it's in the demo; all of them during the open beta | all of them |
| Price | free | paid, unlocked with a licence key |

**Choosing the edition:**
- **The edition is fixed when the app is built,** never a user setting. A Vite mode selects it (for example `vite build --mode desktop`).
- **One place reads it:** the front end's wiring, where the `ProjectStore`, file saving and other implementations are created. Nothing else checks the edition.
- **Each build carries only its own code:** desktop-only code (Tauri plugins, the file store, the licence check) is left out of the web bundle, and the demo's limits are left out of the desktop build.
- **No switching between stores:** an edition always uses its own store, so there's no migration between browser storage and files.

### Desktop shell
- **Tauri v2 wraps the built web app.** The engine, its worker, the three.js preview and the UI are unchanged.
- **A new crate, `step-studio-desktop`, holds the Tauri shell.** It names no adapters: the engine is still the WASM build.
- **Where the desktop differs from a browser:**
  - **Saving a download:** a native Save dialog writes the file, because the browser's download link does nothing in the macOS webview. File saving sits behind an interface, so the web demo keeps the browser download.
  - **Drag and drop:** Tauri's own file-drop handling is turned off, so the HTML drag and drop the applets use (dropping a file to start a project, dragging colours in the colour editor) keeps working.
  - **Security policy:** the content security policy allows `'wasm-unsafe-eval'`, which the WASM engine needs.
  - **No Back button:** the browser's Back button doesn't exist, so in-app navigation (and a keyboard shortcut) is the only way back to the projects list.
- **A native engine is later, not v2.** Running the Rust engine natively through Tauri commands, behind the same `EngineClient`, is a candidate if engine speed or the STEP module's size becomes a problem. It would make `step-studio-desktop` a wiring crate.

### Desktop projects
The desktop keeps both a managed library and project files. Set by the user, 2026-12-03.
- **Library:** every project is autosaved in a projects folder in the app's data directory. The per-applet **Recent projects** lists work as in **Saved projects**.
- **Project files:** **Save As** writes one project as a single file (a zip of the original file and its JSON record), and **Open** reads one.
- **Same record:** both use the fields in **Saved projects**, with the same `schemaVersion` and migrations, so a project reads the same from either.
- **Errors:** the browser's "storage full" and "storage unavailable" cases become disk errors, reported to the user; work in the open project continues.
- **Testing:** the file store is a second `ProjectStore`. Both implementations pass a shared `ProjectStore` conformance suite, written before the file store (there is none today).

### Web demo limits
Set by the user, 2026-12-03. The limits apply only to the web demo, and only after the open beta.

**Project cap:**
- **Per applet:** each applet has its own cap on the number of saved projects.
- **Set in `.env`:** each cap is a Vite environment variable in `web/.env`, one per applet (for example `VITE_FLAT_ART_PROJECT_CAP`), so it changes without touching code. It's read when the app is built, so a new value needs a new build and deploy.
- **Unset means no cap.** No applet has a cap yet.
- **Reaching the cap:** starting a new project is refused, with a notice offering to delete an old one. Nothing is deleted automatically.
- **More projects than the cap** (for example, a cap set after the beta): only the first projects in the **Recent projects** list, up to the cap, can be opened. The list shows the most recently changed first. The rest stay in the list, locked: they can't be opened, but they can be deleted, which unlocks the next one.

**Fewer applets:** each applet's spec says whether that applet is in the web demo, decided per applet. No applet has decided yet.

**Enforcement:** the demo runs entirely on the client, so a determined user can get around any limit. That's accepted: the limits make it a demo, not copy protection. Where possible, a limited feature is left out of the demo build rather than switched off at runtime.

### Distribution and sales
Set by the user, 2026-12-03.
- **Platforms:** Windows and macOS. Linux is later, not v2.
- **Signing:** Windows installers are code-signed, and macOS builds are signed with a Developer ID and notarised, so neither system warns on install.
- **Sales:** sold directly, not through app stores. A payment provider issues the licence keys.
- **Privacy:** the **No server** rule still holds for the user's work. Checking a licence never sends project data or files anywhere.

### Licensing
Set by the user, 2026-12-03.

**Model:** a one-time purchase. It includes every update until the next major version (for example, buying 2.x includes all of 2.x; 3.0 is a new purchase).

**Licences:**

| Licence | Price (USD) | What the buyer may do |
|---|---|---|
| Personal | $20 | Use the app; sell nothing made with it |
| Commercial | $100 | Use the app, and sell anything made with it |

- **Same app:** both licences unlock the same features. They differ only in what the buyer may do with what they make, which the licence agreement (EULA) states; the app doesn't check it.
- **Same price everywhere:** no regional pricing.
- **Discounts:** decided later.

**Seller:** a merchant of record, which sells to the customer and handles sales tax and VAT. The seller's own entity (possibly an LLC) isn't set yet.

### New dependencies
Tauri (MIT or Apache) and the Tauri plugins the desktop uses (dialog, file system, and possibly updater), plus any licensing library, need the user's approval before they're added. Each one's licence must pass the policy in **Stack**.

## Coding standards
- **Rust:**
  - Formatting and linting: `rustfmt`, plus `clippy` with warnings treated as errors (`-D warnings`).
  - `#![forbid(unsafe_code)]` in every crate except the WASM wiring.
  - Errors use `thiserror` per crate and are mapped to `step_studio_domain::Error`. Nothing panics across the WASM boundary.
- **Stages are pure functions:** each takes an input plus settings and returns an output.
  - No I/O, no clocks, and seeded randomness, so results are deterministic.
  - Exporters return bytes, so the caller decides where to save them.
- **Units are explicit types:**
  - `Mm` and `Px` are newtypes, never bare floats.
  - Geometry is stored in mm as `f64`. Adapters that need whole-number coordinates (e.g. a triangulator working in µm) convert inside.
- **Tests at three levels:**
  - unit tests in each crate
  - conformance tests (`testkit`) for each adapter
  - golden tests on `fixtures/` through the CLI
  - property tests with `proptest` for the shared-border map. Every border has two different sides, faces are closed, and meshes are watertight.
- **TypeScript:**
  - `strict` mode, ESLint + Prettier, Vitest for logic.
  - One Playwright smoke test: load an SVG, then download a 3MF.
- **Settings:** one versioned, serde-serialisable `Settings` struct. Old saved settings are migrated, never dropped.

## Not decided yet
All for v2 (see **v2: desktop app and web demo**):
- **Demo applets:** whether each applet is in the web demo after the beta (each applet's spec will say).
- **Project caps:** each applet's cap value after the beta.
- **Pointing to the desktop app:** whether, and where, the web demo mentions the paid desktop app.
- **Project files:** the file extension, and whether **Open** copies the file into the library or edits it where it is.
- **Demo to desktop:** whether the web demo can export project files for the desktop app to open.
- **Licensing** (see **Licensing**):
  - which merchant of record, and the seller's own entity (possibly an LLC)
  - activation: how many machines per key, online activation or an offline check, and moving a licence to a new machine
  - whether a Personal licence can be upgraded to Commercial for the difference, and whether owners of an older major version get an upgrade price
  - discounts, trials, refunds, and the EULA's wording
  - the move out of the open beta: whether beta users get anything, and whether things made during the beta may be sold
- **Updates:** whether the desktop app updates itself (Tauri's updater, with a signing key and a hosted update manifest) or users download new versions.
