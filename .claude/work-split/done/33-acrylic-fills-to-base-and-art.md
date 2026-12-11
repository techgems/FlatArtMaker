# 33: Acrylic: SVG colours to base and lines

**Completed:** 2026-12-10 · commit 39bf758

**Scope:** acrylic applet · **Depends on:** 26 · **Spec:** [`specs/acrylic-flat-to-paint.md`](../../../specs/acrylic-flat-to-paint.md) ("Goal", "Inputs", "From an SVG" → **Colours**); flat art's [SVG input](../../../specs/flat-art.md) and Pipeline steps 1–3

## Goal
Turn an SVG into a **two-label shared-border map**: faces that are **lines** (black) and faces that are **base** (white). Flat art's reader and flattener give the visible shapes as a shared-border map labelled by fill; flat art's colour detection (step 3) groups the fills into detected colours. This task adds the step after them: every detected colour gets a **role**, Lines or Base, and the faces take it. It also adds the settings the acrylic applet needs.

The input is **not rejected for its colours** (spec, **Colours**; set by the user, 2026-12-07 and 2026-12-10). Instead:
- **One colour:** the suggestion decides. A single dark colour is lines and the model is built right away; a single light colour needs the pre-screen.
- **Exactly two colours** (any two, not necessarily black and white): the engine decides the roles itself and the model is built right away. The one with the lower HSL lightness is lines (black) and the one with the higher is base (white).
- **More than two colours:** the user chooses each colour's role in a **pre-screen** (task 45). The engine suggests a role for each colour; the user's choice decides.
- A non-black-and-white SVG gets a **non-blocking warning** saying so, in both cases.

**There is no colour output of any kind other than black and white** (spec, **Goal**). The two output colours are fixed (`Base` white, `Lines` black); reading the input's colours into roles is the only colour decision, and it never puts a third colour anywhere.

## Rules
- Read and flatten **as flat art does** (steps 1 and 2): only what's visible counts, same supported and refused content (gradients, patterns, images, text and the rest are still refused), curves kept, image space 1024 px on the longest side, art bounds from the visible shapes. Reuse the `ShapeReader` and `ShapeFlattener` ports and adapters unchanged.
- **Detected colours** come from flat art's step 3 as it is (`VectorStages::rasterize`): fills that look the same are one colour (near black `≤ 0x20`, then 2.5 ΔE chains, weighted mean colour). This keeps an auto-traced SVG with a dozen near-identical blacks from triggering the pre-screen. If a real hand-made file shows this grouping is wrong for line art, stop and ask.
- **The suggestion:** a colour's **HSL lightness** (`(max + min) / 2` of its sRGB channels, 0–1) below **0.50** suggests **Lines**; **0.50 or above** suggests **Base**. It is only a suggestion: the user can overrule it in the pre-screen. Note the rule's known oddity: fully saturated colours (`#ff0000`, `#0000ff`, `#ffff00`) sit at exactly 0.50 and suggest Base; tests pin this.
- **Deciding the number of colours:** count the detected colours of the **visible** art. Outside (no visible shape) is not a colour.
- **Two colours:** the **darker** one (lower HSL lightness) is Lines and the lighter is Base, whatever the 0.50 rule says, so a pair like light grey and white still gives lines and base. If the two have equal lightness, the engine can't decide: treat it as needing the pre-screen.
- **One colour:** the suggestion decides. Dark (below 0.50) is Lines and `Ready`: the base comes from the outline with the holes filled (task 34), as for line art drawn in black only. Light leaves no Lines, so `NeedsChoice`. A gap in a line that encloses outside is what refuses such a file, and that check is task 47's.
- **Zero colours** (nothing visible): an error, as flat art gives for an empty SVG.
- **At least one colour must be Lines** to build a model. A role choice that leaves every colour as Base is refused, with a message saying why. All colours Lines is allowed.
- **No threshold:** the colours say which faces are lines, as before. (The brightness threshold is the image path's, task 41.)
- **Outside** stays what flat art calls outside: areas no visible shape covers. Holes in the base are filled later (task 34); this task only labels faces.

## Deliverables
- **Domain (`step-studio-domain`):**
  - the role type `Lines` / `Base` and the fixed two-colour palette the exports use (`Base` white, `Lines` black)
  - `ColourRoles`: the user's decisions, a map from detected colour to role, keyed by the colour's identity as flat art keys detected colours (its OKLab value), so a saved project's choices survive re-detection. A colour with no entry takes the suggestion.
  - the **colour inventory** type the UI needs: per detected colour its colour, share of the visible area, suggested role and chosen role; plus a verdict `Ready` (roles decided, build now) or `NeedsChoice`, and whether the SVG is exactly black and white (no warning) or not (warning)
  - `AcrylicSettings`, versioned like `Settings`: line height C and base height B as `LayerHeight` (B is **never optional**: the base is what gets painted), `scale: PrintScale`, `fill_base_holes` (default **on**), `curve_tolerance` and the `ColourRoles`. No colour count, no edit log, and **no minimum line width**: nothing checks line widths on an SVG (spec, **Controls**, dropped 2026-12-08). Defaults are the spec's where it gives one, flat art's otherwise.
  - invalid values can't be built, on construction or when deserialising
- **The stage:**
  - **Prefer reuse.** Express the roles as a `ColourMapping` onto two output colours and call flat art's `VectorStages::recolour`, so same-role neighbours merge exactly as flat art's faces do, and add only what is new: the suggestion rule, the verdict, and the check "at least one Lines". If that needs a **signature change** to `VectorStages` or `ColourMapper`, stop and flag it (`.claude/CLAUDE.md`); the fallback is a new port named for what it does (for example `AreaClassifier`) with its contract, `testkit` suite and one in-house adapter crate.
  - Say in the Outcome which route was taken and why.
  - The inventory and verdict are pure and deterministic: same SVG, same inventory.
- **Fixtures:** `fixtures/acrylic/`: small hand-made SVGs for each case below, plus one real one from the user if they supply it. Ask the user for a real hand-made line-art SVG (Inkscape "Trace Bitmap" output is the expected kind) and one real multi-colour SVG before this task closes.

## Spec
Already written, 2026-12-07, and updated 2026-12-10 for the `Lines` name, one colour, and the gap rule (task 47): the spec's **Goal**, **Inputs**, **From an SVG** → **Colours** and **Pre-screen**, **Controls**, **Preview tabs**, **Saved projects** and **Known limits** now describe the rules above, and the master spec's applet row says the output is only ever black and white. This task implements them and changes no spec text. If the code shows a rule doesn't work, stop and ask.

## Acceptance
- `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings` pass; any new port's conformance suite runs on its adapter.
- Tests cover:
  - exactly black and white: `Ready`, no warning
  - two non-black-and-white colours (`#1a2b6e` and `#f3e9c0`): `Ready`, with the warning, darker is Lines
  - two light colours (`#cccccc` and `#ffffff`): `Ready`, `#cccccc` Lines
  - two equal-lightness colours: `NeedsChoice`
  - one black colour: `Ready`, all Lines; one light colour: `NeedsChoice`
  - three or more colours: `NeedsChoice`, with each suggestion by the 0.50 rule, including `#ff0000` and `#0000ff` suggesting Base
  - user roles override every suggestion; all-Base roles are refused with a clear message; all-Lines is allowed
  - near-identical fills of one colour count as one colour
  - a gradient, text or an image in the SVG is still refused, naming what it is
  - hidden or covered shapes leave no face and no colour
  - same input, same output
- Every face of the result is Lines or Base, and the faces still cover the visible area exactly once.
- No change to flat art's behaviour: its tests and goldens are unchanged.
- Nothing in the output carries a colour other than the two fixed ones: the 3MF palette, the STEP components and any preview show only `Base` white and `Lines` black.

## Outcome
- **Route: reuse.** The chosen roles become a `ColourMapping` onto the fixed palette `Role::palette()` (`White` #ffffff, id 0, slot 1, the base's colour; `Lines` #000000, id 1, slot 2), and flat art's `VectorStages::recolour` runs with no paints. No port, signature or flat-art crate changed, so no new port was needed.
- **Domain** ([`acrylic.rs`](../../../crates/step-studio-domain/src/acrylic.rs)): `Role` (`Lines` / `Base`, the 0.50 suggestion, the fixed palette), `RoleChoice`, `ColourRoles` (keyed by OKLab, a colour chosen twice is refused), `InventoryColour`, `Verdict`, `ColourInventory` (its `mapping()` refuses no lines), `AcrylicSettings` version 1 (C 1.0 mm, B 3.4 mm, fill holes on, curve tolerance 0.02 mm, flat art's defaults). [`colour.rs`](../../../crates/step-studio-domain/src/colour.rs) gains `Oklab::to_rgb`, `Rgb::hsl_lightness`, `Rgb::BLACK` / `WHITE`.
- **Stage** ([`acrylic/colours.rs`](../../../crates/step-studio-pipelines/src/acrylic/colours.rs) in `step-studio-pipelines`): `inventory(palette, roles)` and `recolour(stages, art, inventory)`. Task 36 puts them in `AcrylicPipeline`.
- **Decisions to note:**
  - The white output colour is named `White`, because `ColourName` reserves `Base` for the base part. Part and component names are task 34's.
  - For exactly two colours of different lightness, `suggested` is the darker/lighter decision, not the 0.50 rule.
  - `Ready` needs every role decided (one colour, two colours of different lightness, or a user choice for every colour) and at least one colour as lines. A colour with no choice takes its suggestion, so the CLI can still build a `NeedsChoice` inventory (task 36).
  - No warning only when every detected colour shows as exactly `#000000` or `#ffffff`, so black-only line art gets none.
  - `Oklab::to_rgb` repeats the private copy in `step-studio-mapping`, which was left alone so flat art doesn't change.
- **Fixtures:** `fixtures/acrylic/`, now tracked (`.gitignore`). Tests: [`acrylic_colours.rs`](../../../crates/step-studio-cli/tests/acrylic_colours.rs), read and flattened by flat art's own adapters, plus unit tests in both crates. Flat art's tests and goldens are unchanged.
- **Spec (2026-12-10, set by the user):** the black role is called lines, so "art" means only the input; the acrylic spec and tasks 33–45 were updated to match. A two-colour minimum was set, then dropped the same day: the user's real line-art SVG (Lugia, below) is one black path, and refusing it would refuse the applet's main input. Refusing a gap in an enclosing line replaces it (task 47).
- **Real line art:** `Awaji - Hyogo - Lugia.svg` (the user's, not copied into the repo): one path, black by default, even-odd, 14 faces. One colour, `Ready`, all Lines. Built with flat art's mesh builder at 100 mm, its filled base covers 99.4% of the lid's disc (the rest is the edge notches); with hole-filling off, only the 44% under the lines.
- **Real multi-colour art:** `Coaster - Niigata - Magikarp.svg` (the user's, not copied into the repo): an Affinity export, 15 fills, 79 faces. `#020202` groups with the black outline, giving 14 detected colours and `NeedsChoice`, with the warning. Black is 42.3% of the art and suggested as lines; of the 13 colours, the four darkest small fills (`#3a86bd` 1.5%, `#4b7150` 1.3%, `#626d3c` 0.5%, `#8a1c2c` 0.2%) are also suggested as lines, and the rest as base. With the suggestions as they are, lines are 45.8% of the art. Those four are colour fills, not lines, so the pre-screen (task 45) is where they get overruled; the grouping itself held.
