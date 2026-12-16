# 53: Acrylic: upside-down model, 3MF plates and STEP

**Scope:** acrylic applet · **Depends on:** 52, 34, 36 · **Spec:** [`specs/acrylic-flat-to-paint.md`](../../specs/acrylic-flat-to-paint.md), as task 52 leaves it

**Blocked until the user provides example slicer files** (set by the user, 2026-12-16): an upside-down project set up by hand in each slicer, **Bambu Studio / Orca** and **PrusaSlicer**, with the base and the lines turned over on their own plates. They show how the 3MF's internal config sets up plates, placement and filaments. Record each file under **Examples** before building. Don't guess config names or values from slicer docs: take them from the user's files, as task 51 does for ironing.

## Examples
- None yet.

## Goal
Build the upside-down version's model and downloads in the engine, as the spec now describes them: lines with an inlay, a base with pockets grown by the clearance, a 3MF with each piece upside down on its own plate, and an assembled STEP. The right-side-up version's output doesn't change by a byte.

## Settings
- `AcrylicSettings` (`step-studio-domain/src/acrylic.rs`) gains the version choice: right side up, or upside down with its **clearance** and **inlay depth**. Bump `CURRENT_VERSION`. A project saved before this reads as right side up.
- New types that can't hold invalid values, with the ranges task 52 settles: the clearance, and the inlay depth. The depth's limit, B/2, spans two fields, so the settings type enforces it as well, the way the spec says lowering B lowers the depth.
- Generated for TypeScript by `tsify`, never hand-copied.

## Model
- Stage in `step-studio-pipelines/src/acrylic/`, beside `model.rs`: pure, deterministic, settings in, model out.
- **Lines:** the drawn lines, z = B − d to B + C.
- **Base:** z = 0 to B − d with today's outline, fused with z = B − d to B, where the lines grown by the clearance are cut out. One closed solid per island, no self-intersections.
- Growing by the clearance is a 2D offset of the line shape. Use a vetted crate behind an interface if the workspace has none (third-party dependencies need the user's approval).

## Outputs
- **3MF**, both dialects: each piece turned over, centred on its own plate, `Base` on extruder 1 and `Lines` on extruder 2. Bambu/Orca: plates in one 3MF. PrusaSlicer: whatever task 52 settled (multiple beds, or two files). Plate, placement and filament config copy the user's example files.
- **STEP:** assembled: `Base` and `Lines` components with the lines seated in their pockets, every body a `MANIFOLD_SOLID_BREP`, named and numbered as today.

## Preview data
- **Assembled:** the pieces in place, as the STEP has them.
- **Exploded:** the same pieces, right side up, with the lines moved together beside the base, side by side, keeping their arrangement and a small gap. Not the 3MF's placement: the 3MF turns pieces over and puts them on plates; the preview never turns them over.
- **Piece count:** the black pieces (line pieces) only, counted from the SVG itself, before any model is built: after flattening, only what is visible on top counts (the effective black objects), and black shapes that touch or overlap make one piece. The base isn't counted. The count equals the STEP's `Lines` bodies. The repo's `fixtures/dragonite/dragonite-colored.svg` gives **5**, as the user's example STEP has five line bodies (set by the user, 2026-12-16; checked with `acrylic_export`, suggested roles).
  - Available **at upload,** for the choice screen: a cheap engine call on the flattened, two-label map, with no mesh or STEP built. Before the pre-screen it uses the suggested roles.
- The WASM engine returns all three with the model, through the existing `EngineClient` route.

## Stop and flag first (`.claude/CLAUDE.md` rule)
None of these exist today. Each changes a port, a domain type or the pipeline flow, so propose the change to the user before making it:
- **Plates and placement.** `MeshModel` and `MeshPart` carry no transform or plate, and the `SlicerDialect` contract has no plates (nothing in `crates/` mentions one).
- **Stepped solids.** The `MeshBuilder` and the STEP exporter make each solid one straight extrusion. A base of two stacked extrusions fused into one solid is new to both. A per-applet builder behind the existing port is acceptable; prefer duplication to a mode flag.
- **Two 3MF files from one export,** if PrusaSlicer needs it: `Exporter<MeshModel>` returns one file today.

## Shared ground with task 51
Task 51 (slicer-ready 3MF with ironing) also changes the acrylic 3MF's slicer settings. Whichever lands second builds on the other's dialect changes; the plates and the ironing must both survive in the upside-down 3MF.

## Acceptance
- `cargo test --workspace`, clippy and fmt pass. Any changed port's conformance suite in `step-studio-ports::testkit` covers the new behaviour, and every adapter runs it.
- Golden tests on task 33's ready fixtures, upside down at the default settings:
  - Lines span B − d to B + C; the base spans 0 to B, with pocket floors at B − d.
  - The gap between every line wall and its pocket wall equals the clearance (within the curve tolerance).
  - Base and lines don't overlap, and every mesh is watertight.
  - 3MF, both dialects: two plates (or two files), each piece turned over and centred, deterministic bytes. Opens in PrusaSlicer and in Bambu Studio / Orca: checked by the user with the real slicers, or marked unchecked. Each matches the user's example file's plate setup.
  - STEP: `Base` and `Lines` components only, assembled, every body a `MANIFOLD_SOLID_BREP`.
- Settings tests: depths above B/2 and clearances out of range are refused; a version-1 project reads as right side up.
- The right-side-up goldens and flat art's goldens are unchanged.
- The CLI's `acrylic_export` example takes the version and both values. Run on the Dragonite SVG with B = 1.4, C = 1.0, d = 0.6, the STEP matches the user's example's structure (one base, five line bodies), apart from the clearance and the axis. The user's files stay out of the repo.
- The WASM engine exposes the new settings, the downloads, both layouts and the piece counts.
- Tests: in the exploded layout no piece is turned over, the lines don't overlap the base, and each line keeps its position relative to the others; the piece count equals the STEP's `Lines` body count for each fixture; the Dragonite fixture counts 5; the count at upload needs no model build.
