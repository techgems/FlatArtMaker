# StepStudio: Master specification (draft 4)

The app is called **StepStudio**, named by the user on 2026-12-03. **FlatArtMaker** was its working name, and the code still uses it until it's renamed (see **Crates**).

The app is a set of **applets**. Each one turns one kind of input into files for 3D printing and CAD, such as a 3MF for slicers and a STEP for CAD. Everything runs in the browser and the app is hosted as a static site.

## How the specification is organised
- **This file, the master spec,** holds what every applet shares: the constraints, the stack, the architecture and the coding standards.
- **Each applet has its own spec** in `specs/`: its scope, pipeline, UI, saved data and milestones.
- **An applet spec adds to the master and never contradicts it.** A change here applies to every applet.
- **Section references:** code comments and task files cite sections as `SPEC "<section>"`. That means the section of that name in whichever spec holds it now. Most are in the flat-art spec.
- Split from the single spec on 2026-11-24, at the user's direction.

## IMPORTANT: crate names are out of date
The specs (this file and every applet spec) still name the crates by their old `flatart-*` names, as the code does today. Crates are to be named `step-studio-*` (see **Crates**).
- **When the crates are renamed (task 27), rename them in the specs in the same change:** every crate name in this file and in `specs/`, including the workspace layout, crate tables and interface notes.
- **Then delete this section.**

## Applets
| Applet | Spec | Status |
|---|---|---|
| Flat art: a flat-colour SVG to a colour-separated 3MF, STEP and SVG | [specs/flat-art.md](specs/flat-art.md) | v1 built and deployed (milestones 0–5); image input dropped 2026-11-28 |
| Acrylic flat to paint: black-and-white line art (an image, or the user's own SVG) to a white base with raised black lines, painted by hand with acrylic markers after printing | [specs/acrylic-flat-to-paint.md](specs/acrylic-flat-to-paint.md) | Exploratory; design not settled |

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
| Bindings | `flatart-wasm` (main engine) and `flatart-wasm-step` (STEP only, **loaded only when a STEP download is requested**), built with `wasm-bindgen` and `wasm-pack --target web`. |
| UI | Svelte 5 + TypeScript + Vite, with **no SvelteKit**. The core runs in a Web Worker, wrapped with Comlink. |
| 3D preview | three.js (`OrbitControls`), rendering mesh buffers handed over from WASM. |
| Hosting | Static `dist/` folder on Cloudflare Pages, Netlify or Amplify. |

**STEP library policy:**
- **`truck` is the primary choice.** The last crates.io release (Sep 2024) has no `truck-assembly`, so `flatart-step-truck` depends on `ricosjp/truck` through **git, pinned to an exact commit**. That pin is moved deliberately, with the commit and the reason recorded in the changelog.
- **`monstertruck` is the first fallback.** It's a fork of the same code, so most of the adapter carries over. Switch when a bug or missing feature blocks us and `truck` can't fix it, or won't in time.
- **The hand-written writer (`flatart-step-native`) is the last resort.**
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
- **No third-party types cross an interface.** Signatures use only `flatart-domain` types; adapters convert at their edge.
- **Every interface has a written contract and a conformance suite in `testkit`.**
  - Examples: "faces are closed loops", "triangles cover the polygon exactly once", "export is deterministic for the same input".
  - Every adapter runs that suite in its own tests. A replacement adapter is accepted when it passes the suite.
- **Only the wiring crates (`flatart-cli`, `flatart-wasm*`) name concrete adapters.** Everything else receives `Box<dyn Trait>`, through `Pipeline::builder()`. Speed doesn't suffer, because each call does a whole stage of work.
- **Optional adapters sit behind Cargo features.** This lets the WASM build include only what it ships.

### Crates
**Naming:** every crate is named `step-studio-<job>`. Set by the user, 2026-12-03. Today's crates still use the old `flatart-` prefix until they're renamed, in a task of its own.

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
  - **Today:** the tracing, curve-fitting and pixel crates (`flatart-trace-graph`, `flatart-fit-*`, and `flatart-raster` apart from painting), unused since flat art dropped image input (2026-11-28). The acrylic applet's brightness tracing is expected to use them.

### Front end (`web/`)
- **Engine access:** the UI talks to the engine only through a TypeScript `EngineClient` interface. The implementation calls the worker through Comlink, and tests can use a fake.
- **3D preview:** sits behind a `MeshViewer` interface, implemented with three.js.
- **Saved projects:** handled by a `ProjectStore` interface (see **Saved projects**). The first implementation combines `localStorage` and IndexedDB, and tests can use an in-memory fake.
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

**Possible v2 addition:** export and import a project as a single file (a zip of the original file and JSON), to move projects between devices.

## Coding standards
- **Rust:**
  - Formatting and linting: `rustfmt`, plus `clippy` with warnings treated as errors (`-D warnings`).
  - `#![forbid(unsafe_code)]` in every crate except the WASM wiring.
  - Errors use `thiserror` per crate and are mapped to `flatart_domain::Error`. Nothing panics across the WASM boundary.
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
- None at present.
