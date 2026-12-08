# FlatArtMaker: agent instructions

- **Source of truth:** `SPEC.md` (the master spec, shared by every applet) and the applet specs it links in `specs/` (today `specs/flat-art.md` and `specs/acrylic-flat-to-paint.md`). Do not edit any of them unless the user explicitly asks.
- **Work items:** `.claude/work-split/`. Start at `00-index.md`. Do one task file at a time; its acceptance criteria define done.
- **Every new task is scoped** to one applet (named under its title, with that applet's spec) or to sitewide changes (UI elements, fonts, colours, deploy). A task changes nothing outside its scope; work another applet needs becomes a task of its own.
- **Closing a task:** once its acceptance passes and its work is committed:
  1. Move the task file to `.claude/work-split/done/`.
  2. Under its title, add `**Completed:** YYYY-MM-DD · commit <short hash>`, using the commit that holds the task's work.
  3. In `00-index.md`, tick its box, point its link at `done/`, and fill in its **Completed** cell the same way.
  - If the work isn't committed yet, leave the task open and say so. Never commit just to get a hash.

## Session output
- Precise and succinct. No fluff, no filler, no restating the request, no praise.
- Report results and blockers, not process. Use file links and short lists.

## Build
| Task | Command |
|---|---|
| Rust tests | `cargo test --workspace` |
| Rust lint | `cargo clippy --workspace --all-targets -- -D warnings` |
| Rust format | `cargo fmt --all --check` |
| Dev server (from `web/`) | `npm run dev`: builds the WASM in dev mode, then runs Vite |
| Production build (from `web/`) | `npm run build`: release WASM, then `npm run check`, then `vite build` into `web/dist/` (static, deployable as is) |
| Type check (from `web/`) | `npm run check` |
| Web lint (from `web/`) | `npm run lint`: ESLint, then Prettier `--check` |
| Web format (from `web/`) | `npm run format` |
| Web tests (from `web/`) | `npm test` (Vitest) |
| Whole CI pipeline (repo root) | `./ci.ps1`: every check, test and the production build; stops at the first failure. `-Install` reinstalls the web dependencies with `npm ci` first |

- **How the builds combine:** `wasm-pack` (an npm dev dependency) compiles `crates/step-studio-wasm` into `web/src/generated/step-studio-wasm/`. That folder is generated and git-ignored; never edit it. `web/src/modules/engine/engine.worker.ts` imports it, and Vite bundles the worker and the `.wasm` file.
- **Prerequisites:**
  - MSVC C++ build tools (the host linker, needed for proc macros even when targeting WASM)
  - the `wasm32-unknown-unknown` target, installed automatically by `rust-toolchain.toml`
  - Node 24+

## Deploying
The site is a Cloudflare Pages Direct Upload project, `flatartmaker`, deployed with `./release.ps1` (see the README). `release.ps1` needs a clean tree; commit only if the user says so.
- **Until the v2 general spec stories begin, every deploy goes to production.** Don't ask preview or production, and don't cut a preview branch: run `./release.ps1` on `master`. Once that v2 work starts, this reverts to asking each time, and the preview procedure below applies again.
- **Production:** run `./release.ps1` on `master`.
- **Preview:** also ask when to drop it (for example: after the user has looked at it, at the end of this session, or on a date). Previews are short-lived.
  1. Cut a branch named `preview-<topic>` at the commit to show, run `./release.ps1` on it, then switch back to `master`.
  2. Report the alias URL Wrangler prints (`<branch>.flatartmaker.pages.dev`) and the deployment id.
- **Dropping a preview,** from `web/`:
  1. `npx wrangler pages deployment list --project-name flatartmaker` shows every deployment of that branch; each release makes one.
  2. `npx wrangler pages deployment delete <id> --project-name flatartmaker --force` for each. Without `--force`, the confirmation prompt answers "no" when nothing can type, and nothing is deleted.
  3. Delete the local branch, then confirm the alias URL returns 404.
  - If the drop is due after this session, end the session's final message with the branch, the deployment ids and the agreed drop time.
- **Never delete production deployments.** Rolling back is done in the Cloudflare dashboard.

## Modularity (all code)
Modularity is imperative. Every unit has one clear job and a narrow public surface.

## Rust
- **Modularity is 100% paramount.** Single responsibility at every level: crate, module, type, function.
- **Consumers and providers are separate:**
  - **Consumers** (`step-studio-pipelines`, wiring crates) depend only on **capability interfaces** in `step-studio-ports`, named for what they do: `ShapeReader` (read the SVG), `BorderTracer` (vectorise), `CurveFitter`, `Triangulator`, `Exporter<VectorModel>` (SVG, STEP), `Exporter<MeshModel>` (3MF), `SlicerDialect`.
  - **Providers** (adapter crates) implement one interface each. The third-party library is a private implementation detail of that crate.
- **Swapping a dependency touches only its adapter crate plus one line in the wiring crates.** Examples: the in-house tracer → vtracer, `truck` → `monstertruck`.
  - If a change would alter a port signature, a domain type or the pipeline flow, stop and flag it to the user.
- **No third-party types in the public API** of `step-studio-domain`, `step-studio-ports` or `step-studio-pipelines`. Adapters convert at their edge.
- **Every port** has a documented contract and a conformance suite in `step-studio-ports::testkit`. Every adapter runs that suite.
- **Only wiring crates name concrete adapters** (`step-studio-cli`, `step-studio-wasm*`). Everything else takes `Box<dyn Trait>`.
- **Stages:**
  - pure: input plus settings in, output out
  - deterministic: no I/O, no clocks, seeded randomness
  - exporters return bytes
- **Types:**
  - units are newtypes (`Mm`, `Px`)
  - invalid values can't be constructed (`LayerHeight`, `MinFeatureWidth`, `PrintScale`)
- **Errors:** `thiserror` per crate, mapped to `step_studio_domain::Error`. Nothing panics across the WASM boundary.
- **Safety:** `unsafe_code` is forbidden everywhere except `step-studio-wasm*`, where it is `deny`.

## Front end (Svelte 5 + TypeScript, Vite, no SvelteKit)
- **Skills:**
  - Before creating or editing any `.svelte`, `.svelte.ts` or `.svelte.js` file, invoke `svelte-code-writer` and `svelte-core-bestpractices`.
  - Prefer delegating that work to the `svelte-file-editor` agent.
  - Validate every changed Svelte file with `npx @sveltejs/mcp svelte-autofixer <file> --svelte-version <package.json version>` until it reports no issues.
  - For any `.ts` file, invoke `typescript-conventions`.
- **The DRY spectrum:** aim for **60–70% DRY**.
  - Extract shared logic and components where reuse is natural.
  - If a component can only be made reusable through contortions (a growing pile of props or mode flags), write separate components even if they look alike.
  - Duplication is cheaper than the wrong abstraction.
- **Structure is by module:** `src/modules/<module>/` holds `components/`, `utils/`, state (`*.svelte.ts`) and `index.ts`.
  - A whole module may have its own `utils/` folder. Utils live with the module they serve; there's no global grab-bag.
  - `src/shared/` is only for code that is truly cross-module.
  - Other modules import a module **only through its `index.ts`**.
- **State:**
  - Components display things.
  - State lives in `.svelte.ts` classes using `$state`, shared with `createContext`.
- **Boundaries:** the UI never imports WASM or three.js directly. It goes through the `EngineClient`, `MeshViewer` and `ProjectStore` interfaces.
- **Shared types:** types shared with Rust are generated (`tsify`) and never hand-copied.
