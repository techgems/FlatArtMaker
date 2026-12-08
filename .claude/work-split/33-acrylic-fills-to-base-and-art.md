# 33: Acrylic: SVG colours to base and art

**Scope:** acrylic applet · **Depends on:** 26 · **Spec:** [`specs/acrylic-flat-to-paint.md`](../../specs/acrylic-flat-to-paint.md) ("Goal", "Inputs", "From an SVG" → **Colours**); flat art's [SVG input](../../specs/flat-art.md) and Pipeline steps 1–3

## Goal
Turn an SVG into a **two-label shared-border map**: faces that are **art** (black) and faces that are **base** (white). Flat art's reader and flattener give the visible shapes as a shared-border map labelled by fill; flat art's colour detection (step 3) groups the fills into detected colours. This task adds the step after them: every detected colour gets a **role**, Art or Base, and the faces take it. It also adds the settings the acrylic applet needs.

The input is **not rejected for its colours** (spec, **Colours**; set by the user, 2026-12-07). Instead:
- **Two colours or fewer** (any two, not necessarily black and white): the engine decides the roles itself and the model is built right away. Black is interpreted as the one with lowest lightness (using HSL) and white with the higher lightness.
- **More than two colours:** the user chooses each colour's role in a **pre-screen** (task 45). The engine suggests a role for each colour; the user's choice decides.
- A non-black-and-white SVG gets a **non-blocking warning** saying so, in both cases.

**There is no colour output of any kind other than black and white** (spec, **Goal**). The two output colours are fixed (`Base` white, `Art` black); reading the input's colours into roles is the only colour decision, and it never puts a third colour anywhere.

## Rules
- Read and flatten **as flat art does** (steps 1 and 2): only what's visible counts, same supported and refused content (gradients, patterns, images, text and the rest are still refused), curves kept, image space 1024 px on the longest side, art bounds from the visible shapes. Reuse the `ShapeReader` and `ShapeFlattener` ports and adapters unchanged.
- **Detected colours** come from flat art's step 3 as it is (`VectorStages::rasterize`): fills that look the same are one colour (near black `≤ 0x20`, then 2.5 ΔE chains, weighted mean colour). This keeps an auto-traced SVG with a dozen near-identical blacks from triggering the pre-screen. If a real hand-made file shows this grouping is wrong for line art, stop and ask.
- **The suggestion:** a colour's **HSL lightness** (`(max + min) / 2` of its sRGB channels, 0–1) below **0.50** suggests **Art**; **0.50 or above** suggests **Base**. It is only a suggestion: the user can overrule it in the pre-screen. Note the rule's known oddity: fully saturated colours (`#ff0000`, `#0000ff`, `#ffff00`) sit at exactly 0.50 and suggest Base; tests pin this.
- **Deciding the number of colours:** count the detected colours of the **visible** art. Outside (no visible shape) is not a colour.
- **Two colours:** the **darker** one (lower HSL lightness) is Art and the lighter is Base, whatever the 0.50 rule says, so a pair like light grey and white still gives art and base. If the two have equal lightness, the engine can't decide: treat it as needing the pre-screen.
- **One colour:** if only one color can be detected from the SVG, reject said SVG with a message pointing to the idea that it doesn't have more than one color and cannot be processed.
- **Zero colours** (nothing visible): an error, as flat art gives for an empty SVG.
- **At least two Art colour is required** to build a model. All colours Art is allowed.
- **No threshold:** the colours say which faces are art, as before. (The brightness threshold is the image path's, task 41.)
- **Outside** stays what flat art calls outside: areas no visible shape covers. Holes in the base are filled later (task 34); this task only labels faces.

## Deliverables
- **Domain (`step-studio-domain`):**
  - the role type `Art` / `Base` and the fixed two-colour palette the exports use (`Base` white, `Art` black)
  - `ColourRoles`: the user's decisions, a map from detected colour to role, keyed by the colour's identity as flat art keys detected colours (its OKLab value), so a saved project's choices survive re-detection. A colour with no entry takes the suggestion.
  - the **colour inventory** type the UI needs: per detected colour its colour, share of the visible area, suggested role and chosen role; plus a verdict `Ready` (roles decided, build now) or `NeedsChoice`, and whether the SVG is exactly black and white (no warning) or not (warning)
  - `AcrylicSettings`, versioned like `Settings`: art height C and base height B as `LayerHeight` (B is **never optional**: the base is what gets painted), `scale: PrintScale`, `fill_base_holes` (default **on**), `curve_tolerance` and the `ColourRoles`. No colour count, no edit log, and **no minimum line width**: nothing checks line widths on an SVG (spec, **Controls**, dropped 2026-12-08). Defaults are the spec's where it gives one, flat art's otherwise.
  - invalid values can't be built, on construction or when deserialising
- **The stage:**
  - **Prefer reuse.** Express the roles as a `ColourMapping` onto two output colours and call flat art's `VectorStages::recolour`, so same-role neighbours merge exactly as flat art's faces do, and add only what is new: the suggestion rule, the verdict, and the check "at least one Art". If that needs a **signature change** to `VectorStages` or `ColourMapper`, stop and flag it (`.claude/CLAUDE.md`); the fallback is a new port named for what it does (for example `AreaClassifier`) with its contract, `testkit` suite and one in-house adapter crate.
  - Say in the Outcome which route was taken and why.
  - The inventory and verdict are pure and deterministic: same SVG, same inventory.
- **Fixtures:** `fixtures/acrylic/`: small hand-made SVGs for each case below, plus one real one from the user if they supply it. Ask the user for a real hand-made line-art SVG (Inkscape "Trace Bitmap" output is the expected kind) and one real multi-colour SVG before this task closes.

## Spec
Already written, 2026-12-07: the spec's **Goal**, **Inputs**, **From an SVG** → **Colours** and **Pre-screen**, **Controls**, **Preview tabs**, **Saved projects** and **Known limits** now describe the rules above, and the master spec's applet row says the output is only ever black and white. This task implements them and changes no spec text. If the code shows a rule doesn't work, stop and ask.

## Acceptance
- `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings` pass; any new port's conformance suite runs on its adapter.
- Tests cover:
  - exactly black and white: `Ready`, no warning
  - two non-black-and-white colours (`#1a2b6e` and `#f3e9c0`): `Ready`, with the warning, darker is Art
  - two light colours (`#cccccc` and `#ffffff`): `Ready`, `#cccccc` Art
  - two equal-lightness colours: `NeedsChoice`
  - one black colour: `Ready`; one white colour: `NeedsChoice`
  - three or more colours: `NeedsChoice`, with each suggestion by the 0.50 rule, including `#ff0000` and `#0000ff` suggesting Base
  - user roles override every suggestion; all-Base roles are refused with a clear message; all-Art is allowed
  - near-identical fills of one colour count as one colour
  - a gradient, text or an image in the SVG is still refused, naming what it is
  - hidden or covered shapes leave no face and no colour
  - same input, same output
- Every face of the result is Art or Base, and the faces still cover the visible area exactly once.
- No change to flat art's behaviour: its tests and goldens are unchanged.
- Nothing in the output carries a colour other than the two fixed ones: the 3MF palette, the STEP components and any preview show only `Base` white and `Art` black.
