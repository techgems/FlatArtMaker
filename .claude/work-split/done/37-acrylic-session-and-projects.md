# 37: Acrylic: engine client, session and saved projects

**Completed:** 2026-12-11 · commit f0cbb68

**Scope:** acrylic applet · **Depends on:** 36, 29 · **Spec:** [`specs/acrylic-flat-to-paint.md`](../../../specs/acrylic-flat-to-paint.md) ("Saved projects"); the master spec's **Saved projects** and **UI shell**

## Goal
The web side of the acrylic engine, without any page yet: a client for the acrylic WASM class, a session that opens an SVG through it, and saved projects that hold what the spec lists. Task 38 builds the page on top.

## Deliverables
- **Engine client:** an acrylic client interface in `modules/engine` (or a module of its own, if that keeps `engine` narrow), a worker-backed implementation, a fake for tests, and the same contract tests flat art's client has. The UI never imports WASM directly (`.claude/CLAUDE.md`). The worker loads the acrylic class lazily, from the same `.wasm`.
- **Session:** opens an SVG through the acrylic client, holds the settings, exposes the colour inventory and verdict (`Ready` or `NeedsChoice`) so task 45 can route to the pre-screen, and exposes the report, mesh parts and downloads as state in `.svelte.ts` classes (`$state`, shared with `createContext`). It is its own module; it doesn't extend flat art's session with mode flags.
- **Saved projects:** the project record gets `applet: 'acrylic-flat-to-paint'` (the applet field task 29 added; schema bumps only if the record changes shape). It stores the original file, the settings (including the user's **colour roles**, task 33) and `schemaVersion`, and **no edit log** (spec). It lives under `/acrylic-flat-to-paint/<id>` and shows in **Recent projects** for its applet only. Opening one restores the same model; an invalid saved setting never throws (falls back to the default and says so).
- **Thumbnails** for the project cards: from the 3D result or the original, whichever the existing store already supports; no new store code beyond the applet's own entry.
- **Unit tests** (Vitest): the session's state transitions (open, change setting, error), the saved-project round trip, a project saved by flat art never appearing under acrylic.

## Rules
- Invoke the Svelte and TypeScript skills named in `.claude/CLAUDE.md` for every `.svelte`, `.svelte.ts` and `.ts` file, and run `svelte-autofixer` on every changed Svelte file.
- Other modules import a module only through its `index.ts`.
- Nothing in flat art changes behaviour; its tests stay green.

## Acceptance
- `npm run check`, `npm run lint`, `npm test` pass in `web/`; `./ci.ps1` passes.
- The engine client's contract tests pass against both the fake and the real worker client.
- A saved acrylic project reopens with the same settings; a flat-art project list is unchanged.
- `/` still loads no engine and no `.wasm` (task 30's rule).

## Outcome
- **Engine client** (in `modules/engine`, the only module that touches WASM or `Worker`): `AcrylicEngineClient` with `version`, `loadSvg`, `setSettings`, `inventory`, `detectedLabels`, `report`, `mesh`, `export3mf`, `exportStep` and `dispose`.
  - `createWorkerAcrylicEngineClient` runs `acrylic-engine.worker.ts`, a worker of its own on the same `.wasm` as flat art's, using only `AcrylicEngine`. STEP loads on first use from `step-studio-wasm-step`, as for flat art.
  - `createLazyAcrylicEngineClient` makes the worker on the first call. `App.svelte` wires it as `setAcrylicEngineClient(...)`, beside flat art's client.
  - `createFakeAcrylicEngineClient` follows the engine's colour rule (darkness for two colours, otherwise lightness below 0.5 is lines; `ready` once every colour has a role) with canned geometry. The SVG reader both fakes use moved to `utils/fake-svg.ts`.
  - `acrylicEngineClientContract` (12 cases) passes against the fake and the real WASM host, run in-process as flat art's contract is.
- **One engine addition:** `AcrylicEngine.inventory()` (Rust, `step-studio-wasm`) gives the colours and verdict under the current settings without building, so reopening a project with saved roles gets its verdict. A Rust test covers it.
- **Session** (`modules/acrylic-session`): `AcrylicSession` opens an SVG, holds the settings, and exposes `inventory`, `verdict`, `report` (size, parts, colour warning) and `progress`. Nothing is built while the verdict is `needsChoice`. Changes are debounced and stale results dropped, as in flat art's session; invalid saved settings fall back to the defaults with a message. Downloads reuse flat art's `Downloads` class, whose source now needs only `export3mf` and `exportStep` (`exportSvg` is optional, and an acrylic session has none).
- **Saved projects:** `ProjectWork` is now the applet's own work (`settings`, plus `edits` only for flat art), and `Projects<W>` takes the applet's work type (flat art passes `SessionWork`, acrylic `AcrylicWork`). An acrylic record stores the original SVG, `applet: 'acrylic-flat-to-paint'`, the settings with the colour roles, and no `edits`. No schema bump: flat art's records keep their shape, and `migrate` accepts a record without `edits`. Thumbnails are the original file, as the store already does.
- **Tests:** engine contract (fake + WASM) and the lazy client; session transitions (open, needs choice, roles, debounce, size, refused settings, failed SVG, saved round trip, fallback, autosave, downloads, close); acrylic project round trip, saving, per-applet lists, a flat-art project sent to flat art.
