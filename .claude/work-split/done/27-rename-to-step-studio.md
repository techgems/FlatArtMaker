# 27: Rename the crates to `step-studio-*`

**Completed:** 2026-12-03 · commit 11c50c3

**Scope:** sitewide (every crate and the code that names them) · **Depends on:** 26 · **Spec:** [`SPEC.md`](../../../SPEC.md) ("Crates")

## Goal
The app is called **StepStudio** (set by the user, 2026-12-03). Every crate is renamed from `flatart-<job>` to `step-studio-<job>`, as the master spec's **Crates** says. Behaviour doesn't change.

## Why after 26
Task 26 deletes `flatart-quant-kmeans` and edits most crates. Renaming first would make 26 rework renamed paths.

## Work
- Rename every crate folder, package name, workspace member and path dependency: `crates/flatart-<job>` → `crates/step-studio-<job>` (Rust names `step_studio_<job>`).
- Update every `use`, doc comment and README or task text that names a crate, and `.claude/CLAUDE.md` (crate names in the Rust rules and the build notes).
- The WASM output folder `web/src/generated/flatart-wasm/` and its imports follow the new crate name.
- **The specs, in the same change** (the user's standing request for this rename): every crate name in `SPEC.md` and `specs/`. Then delete the master spec's **IMPORTANT: crate names are out of date** section.

## Ask the user before changing
These are outward-facing or break saved data. List them with a recommendation; change none without a yes:
- the CLI binary name (`flatart`)
- the `flatart:` `localStorage` prefix and the IndexedDB names: renaming loses every saved project unless the old keys are migrated
- the Cloudflare Pages project `flatartmaker` and its URL
- the `.flatart` project-file extension in the spec's v2 idea
- the repository and folder name

## Decisions (the user, 2026-12-03)
- **StepStudio is the outward-facing name.** The page title and header say StepStudio, and a STEP file's originating system is `StepStudio` (was `FlatArtMaker`). That header line is the one deliberate change to the CLI's output; the 3MF and SVG are unchanged, and the parts keep their names.
- **The CLI binary is `stepstudio`.**
- **Kept:** the `flatart:` `localStorage` prefix and the `flatart` IndexedDB, so saved projects open without a migration; the Pages project `flatartmaker` and its URL, for now.
- **The repository and folder:** the user renames them later.
- **The `.flatart` extension:** nothing to do. The spec had already dropped it (commit `5e54016`).

## Acceptance
- `./ci.ps1` passes.
- `cargo metadata` lists no package named `flatart-*`.
- No spec names a `flatart-*` crate, and the master spec's **IMPORTANT** section is gone.
- The CLI's golden outputs are byte-identical to before the rename (apart from the STEP originating system, per **Decisions**).
- In the built-in browser, a project saved before the rename still opens.
