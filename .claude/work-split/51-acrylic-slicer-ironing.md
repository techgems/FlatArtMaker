# 51: Acrylic: slicer-ready 3MF with ironing on the base's top layers

**Scope:** acrylic applet · **Depends on:** 34, 36 · **Spec:** [`specs/acrylic-flat-to-paint.md`](../../specs/acrylic-flat-to-paint.md) ("Outputs")

## Goal
Today the acrylic 3MF (task 34) carries geometry only: `Base` on extruder 1 and `Lines` on extruder 2, with no print settings. The user wants a slicer-optimised 3MF: one that opens with the right settings already set, chiefly **ironing on the last (top) layers of the base**, so the faces to paint come out smooth. Asked by the user, 2026-12-16.

## Blocked until
The user provides the example files. Record each under **Examples** before building. Don't guess setting names or values from slicer docs: take them from the user's files.

Decided by the user (2026-12-16):
- **Ironing applies to the `Base` part only.** `Lines` is not ironed.
- **Slicers:** PrusaSlicer (`prusa` dialect) and Bambu Studio (`bambu` dialect). Orca isn't a target. Task 34 checked the Bambu file in Orca because Bambu Studio wasn't installed, so the slicer check here needs Bambu Studio.

Still needed from the user:
- One 3MF for each of the two slicers, saved from that slicer with the settings the user wants. If possible, start from an acrylic piece this app exported (for example Umbreon), so a diff against our output shows exactly which settings changed.
- Any other settings that should come with it (layer height, top layers, ironing speed, flow and spacing), and whether any of them follow the user's B and C.

## Examples
– (none yet)

## Build (once unblocked)
- Find where the settings live in each example (project-wide config or per-object/per-part config inside the 3MF) and write them from the existing `SlicerDialect` adapters, keeping the bytes deterministic.
- Acrylic only: flat art's 3MF must not change. If the dialects need per-applet or per-part settings, prefer a separate settings input over a mode flag.
- **Stop and flag** if this changes the `SlicerDialect` or `Exporter<MeshModel>` port signature, a domain type, or the pipeline flow (`.claude/CLAUDE.md`).
- **Spec:** "Outputs" says nothing about print settings. Adding ironing to it is a spec change: ask the user before editing the spec, and don't edit it silently.

## Acceptance
- Golden tests: the acrylic 3MF in each covered dialect carries the agreed settings and matches the user's example in those settings; bytes stay deterministic.
- Flat art's 3MF goldens are unchanged.
- Ironing is set on `Base` only; `Lines` carries no ironing setting.
- The user opens each file in PrusaSlicer and Bambu Studio and confirms that only the base's top layers are ironed (or the item is marked unchecked).
- `cargo test --workspace`, clippy and `cargo fmt --all --check` pass; any dialect conformance suite still runs on every adapter.

## Not in this task
- Slicer settings for flat art (a task of its own if wanted).
- A UI control to turn ironing on or off, unless the user asks for one once the examples are in.
