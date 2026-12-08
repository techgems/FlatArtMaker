# 46: One pipeline per applet: `step-studio-pipelines`

**Completed:** 2026-12-08 · commit cb09c59

**Scope:** sitewide (engine layout) · **Depends on:** – · **Spec:** [`SPEC.md`](../../../SPEC.md) ("Crates"), [`specs/flat-art.md`](../../../specs/flat-art.md) ("Engine layout", "Interface rules")

## Goal
The crate was created when flat art was the only applet, so its one pipeline type is called `Pipeline` and the crate is singular. The app is going to have **many applets, one pipeline each** (set by the user, 2026-12-08). Rename the crate to the plural and give every pipeline type a name that says which applet it serves, so no call site has to infer it from context.

**Do this before any acrylic engine work** (task 36 builds the second pipeline). A rename is cheapest while there is one consumer to update.

## The change
| Today | After |
|---|---|
| crate `step-studio-pipeline` | crate `step-studio-pipelines` (directory, `Cargo.toml` name, workspace dependency) |
| `Pipeline` | `FlatArtPipeline`, in a `flat_art` module |
| `PipelineBuilder` | `FlatArtPipelineBuilder`, with it |
| `THUMBNAIL_SIDE`, `engine_info()`, the `cache` and `thumbnail` modules | unchanged, at the crate root: shared mechanism, not one applet's flow |

- **Both the module and the type name carry the applet.** `flat_art::FlatArtPipeline` reads twice, but the type travels on its own into signatures, `use` lines and error messages, and that's where the applet has to be legible.
- **Task 36 then adds `acrylic::AcrylicPipeline`** by the same pattern. If `AcrylicFlatToPaintPipeline` is wanted instead, to match the applet id, ask before choosing.
- **No behaviour changes.** This is a rename and a module move, nothing else.

## Blast radius (checked 2026-12-08)
- **Workspace:** [`Cargo.toml`](../../../Cargo.toml), `crates/step-studio-pipeline/Cargo.toml`.
- **Consumers,** the only two: `step-studio-cli` (`Cargo.toml`, `src/job.rs`, `src/lib.rs`, `src/main.rs`, `src/wiring.rs`, `tests/svg_import.rs`) and `step-studio-wasm` (`Cargo.toml`, `src/lib.rs`, `src/project.rs`, `src/tests.rs`, `src/wiring.rs`). `step-studio-wasm-step` doesn't use it.
- **`step-studio-cli` re-exports the type** (`pub use step_studio_pipeline::Pipeline;`), so its public surface changes too.
- **Docs:** [`specs/flat-art.md`](../../../specs/flat-art.md)'s **Engine layout** tree and its **Interface rules**; [`SPEC.md`](../../../SPEC.md) if it names the crate; [`README.md`](../../../README.md) if it does; `.claude/CLAUDE.md`'s Rust section ("**Consumers** (`step-studio-pipeline`, wiring crates)").
  - **`.claude/CLAUDE.md` has the user's own uncommitted edits.** Change only that crate name in it, and leave everything else exactly as found.
  - **Don't rewrite `.claude/work-split/done/`.** Those files record what was true when each task closed.
- **The spec edit is the rename itself,** which the user asked for, so it needs no separate approval. Any other spec wording: stop and ask.

## Deliverables
- The crate renamed and its contents split as above, with the `flat_art` module documented as one applet's flow and the crate root as what every applet shares.
- Every consumer and doc updated; nothing still names `step-studio-pipeline` outside `done/`.
- The crate's own doc comment says the rule: one pipeline type per applet, named for it, never a mode flag on another applet's pipeline.

## Outcome (2026-12-08)
**Layout as built:**
```
crates/step-studio-pipelines/src/
  lib.rs          the one-per-applet rule, THUMBNAIL_SIDE, engine_info() and its test
  cache.rs        shared mechanism
  thumbnail.rs    shared mechanism
  flat_art/
    mod.rs        re-exports FlatArtPipeline and FlatArtPipelineBuilder
    builder.rs
    pipeline.rs
    tests.rs
```
- **The root re-exports both types** (`pub use flat_art::{FlatArtPipeline, FlatArtPipelineBuilder}`), so a wiring crate writes `step_studio_pipelines::FlatArtPipeline` rather than `step_studio_pipelines::flat_art::FlatArtPipeline`, which stutters. The module gives the separation; the type name carries the applet.
- **`engine_info`'s test moved to `lib.rs`.** It was in flat art's test module, testing a crate-root function; the separation this task is for makes that the wrong home.
- **The LSP rename missed two kinds of site,** worth knowing for the next rename:
  - **Grouped imports.** `use step_studio_pipeline::{Pipeline, THUMBNAIL_SIDE};` (`step-studio-wasm/src/project.rs`) and `use step_studio_cli::{Job, Pipeline};` (`step-studio-cli/tests/svg_import.rs`) kept the old name while every *use* of the type was renamed. The compiler caught both, one at a time.
  - **Intra-doc links.** `` [`Pipeline`] `` in `step-studio-cli/src/lib.rs` and `flat_art/builder.rs`: no compiler error and no clippy warning, so only a text search finds them.
- **rustfmt orders `use super::` before `use crate::`,** so moving a file into a module can fail the format check even when nothing else changed.

**Checked:** `./ci.ps1` green end to end (format, lint, Rust tests 86 s, web build, web lint, web tests). No fixture or golden file changed, so the CLI's 3MF, STEP and SVG output is byte-identical. In the dev server, `/flat-art` shows **Engine v0.1.0** — `engine_info()` through the renamed crate, the worker and the WASM boundary — and Dragonite opens with its 13 colours, the settings, both preview tabs and all three download buttons; the 3D model renders. The only console error was from a `/@fs/` fetch of the fixture that Vite refused (my own probe, not the app).

## Acceptance
- `./ci.ps1` passes.
- `grep -rE "step[-_]studio[-_]pipeline\b"` finds nothing outside `.claude/work-split/done/`.
- `cargo tree -p step-studio-cli` and `-p step-studio-wasm` list `step-studio-pipelines`.
- The CLI builds Dragonite, Charmander and Gyarados (3MF, STEP, SVG) **byte-identical** to before this task: a rename changes no output.
- Flat art in the browser is unchanged: a project opens, edits and downloads as before, with no console errors.
