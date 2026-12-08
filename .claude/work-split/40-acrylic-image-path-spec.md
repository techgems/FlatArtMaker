# 40: Acrylic: spec wording for the image path

**Scope:** acrylic applet · **Depends on:** 45 · **Spec:** [`specs/acrylic-flat-to-paint.md`](../../specs/acrylic-flat-to-paint.md) ("From an image", "Controls")

## Goal
Before any image-path code (tasks 41–44), make the acrylic spec stand on its own. The user set the order on 2026-12-03: hand-made SVGs first, brightness tracing only after that part is polished. This task starts once task 45 is done and the user says the SVG path is polished.

**This is a spec change.** Draft the wording, show it to the user, and write it only once approved (index rule: specs are never edited silently).

## What needs fixing
1. **Stale citations.** "From an image" cites flat art's Pipeline steps 1, 6 and 7 and its thin-feature fix. Task 26 deleted those sections from the flat-art spec when image input was dropped. Move their descriptions into the acrylic spec in their own words: how **outside** and the **art bounds** come from the alpha channel, the **upscale** and the **morphological opening** behind thin features, and **border tracing and curve fitting** into the shared-border map. The behaviour doesn't change; the spec just stops pointing at removed text. The "Pipeline steps 8 and 9" cited under **Outputs** are now steps 6 and 7 of flat art; fix those references too.
2. **Brightness formula.** The spec says to match Inkscape's "Trace Bitmap" brightness cutoff and "confirm its exact formula before implementing". Look it up in Inkscape's current source and documentation, quote nothing long, and state the formula (channel weights, alpha handling, what "darker than" means at exactly the threshold). Check the 0.450 default and the 0.000–1.000 scale against what Inkscape offers.
3. **Open points the implementing tasks need:** whether speckle merging applies to the two-label map and with what default; how a transparent PNG with an opaque white background is treated (the spec says transparent means outside, and nothing else does); whether grey input is allowed or warned about.

## Deliverables
- The drafted wording, shown to the user, then written once approved.
- A short list of any decision the user made, recorded in the spec's own style (set by the user, date).

## Acceptance
- The acrylic spec cites no flat-art section that no longer exists.
- The brightness formula is written out and its source named.
- The user has approved the final text; no behaviour in the spec changed except where the user said so.
