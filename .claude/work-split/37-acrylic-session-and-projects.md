# 37: Acrylic: engine client, session and saved projects

**Scope:** acrylic applet · **Depends on:** 36, 29 · **Spec:** [`specs/acrylic-flat-to-paint.md`](../../specs/acrylic-flat-to-paint.md) ("Saved projects"); the master spec's **Saved projects** and **UI shell**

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
