# FlatArtMaker: Master specification (draft 4)

**FlatArtMaker** is a working name; the app will be renamed.

The app is a set of **applets**. Each one turns one kind of input into files for 3D printing and CAD, such as a 3MF for slicers and a STEP for CAD. Everything runs in the browser and the app is hosted as a static site.

## How the specification is organised
- **This file, the master spec,** holds what every applet shares: the constraints, the stack, the architecture and the coding standards.
- **Each applet has its own spec** in `specs/`: its scope, pipeline, UI, saved data and milestones.
- **An applet spec adds to the master and never contradicts it.** A change here applies to every applet.
- **Section references:** code comments and task files cite sections as `SPEC "<section>"`. That means the section of that name in whichever spec holds it now. Most are in the flat-art spec.
- Split from the single spec on 2026-11-24, at the user's direction.

## Applets
| Applet | Spec | Status |
|---|---|---|
| Flat art: a flat-colour image or SVG to a colour-separated 3MF, STEP and SVG | [specs/flat-art.md](specs/flat-art.md) | v1 built and deployed (milestones 0–5) |
| Acrylic flat to paint: black-and-white line art (an image, or the user's own SVG) to a white base with raised black lines, painted by hand with acrylic markers after printing | [specs/acrylic-flat-to-paint.md](specs/acrylic-flat-to-paint.md) | Exploratory; design not settled |

## Rules for every applet
- **No server:** nothing is uploaded and all processing happens on the client.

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

### Front end (`web/`)
- **Engine access:** the UI talks to the engine only through a TypeScript `EngineClient` interface. The implementation calls the worker through Comlink, and tests can use a fake.
- **3D preview:** sits behind a `MeshViewer` interface, implemented with three.js.
- **Saved projects:** handled by a `ProjectStore` interface (see the flat-art spec, **Saved projects**). The first implementation combines `localStorage` and IndexedDB, and tests can use an in-memory fake.
- **Shared types:** the types passed between Rust and TypeScript (`Settings`, `Palette`, results) are **generated from the Rust types** with `tsify`, so they are defined in one place.
- **Svelte components:**
  - Components only display things; state lives in `.svelte.ts` stores (runes).
  - Components never import WASM or three.js directly.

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
  - One Playwright smoke test: load an image, then download a 3MF.
- **Settings:** one versioned, serde-serialisable `Settings` struct. Old saved settings are migrated, never dropped.

## Not decided yet
- **The app's name.**
- **How the UI presents applets:** how the user picks one, and the shell around them. The user is still deciding.
- **Saved projects across applets:** one project list for every applet, or one per applet.
- **Shared crates:** which of today's `flatart-*` crates (STEP, 3MF, mesh, triangulation) every applet shares, and what they're named once they're no longer flat-art only.
