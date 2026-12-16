# 52: Acrylic: spec wording for the upside-down version

**Scope:** acrylic applet · **Depends on:** 45 · **Spec:** [`specs/acrylic-flat-to-paint.md`](../../specs/acrylic-flat-to-paint.md) ("Output model", "Outputs", "Controls", "Saved projects", "Known limits")

## Goal
The user asked for a second way to build an acrylic piece, the **upside-down version** (2026-12-16). The base and the lines print as **separate pieces**, each **upside down** so its visible face gets the textured plate's finish. The person with the printed object paints the base, then presses the black lines into it and glues them. Best for art whose lines are continuous. Today's model becomes the **right-side-up version**, unchanged.

**This is a spec change.** Draft the wording, show it to the user, and write it only once approved (index rule: specs are never edited silently). Tasks 53 and 54 build what this task writes.

## What the user set (2026-12-16)
- **A choice at the start.** After upload, the first thing shown is **upside down** or **right side up**, illustrated with artwork the user will provide. Nothing proceeds until the user picks one.
- **Clearance.** A small gap between the lines and the base pockets they fit into, so they go in by hand.
- **Two plates.** The 3MF puts the lines on one plate and the base on another, **both upside down**.
- **Two extra sliders, upside down only:** **Line art clearance** (default 0.1 mm) and **Inlay depth** (at most half the base height B).
- **A way back to switch version** from the model page.
- **A piece count**, at the choice and on the model page.
- **A note beside it:** the upside-down version is made for **single-object art**. Prominent at the choice, quieter on the model page.
- **Two preview views:** a toggle between **Assembled** and **Exploded**, upside down only. Exploded puts the lines beside the base. Both stay right side up: the preview differs from the 3MF so the user never has to pan around to see anything.

## The user's example (reference, kept out of the repo)
`Dragonite Plane - Upside Down.step`, made from the Dragonite SVG. Measured on 2026-12-16 (millimetres; that file's thickness axis is X, ours is z):
- One part, six `MANIFOLD_SOLID_BREP`s: `Base` × 1 and `Blacks` × 5 (the outline and four islands). Ours stay named `Lines`.
- **Base:** 1.4 mm thick (B), with pockets 0.6 mm deep where the lines go. Its top face sits between the lines, as today.
- **Lines:** from 0.6 mm below the base's top to 1.0 mm above it: C = 1.0 as today, plus a 0.6 mm inlay (d). d ≤ B/2 holds (0.6 ≤ 0.7).
- **No clearance:** the pocket walls coincide with the line walls. The tool adds the clearance.
- **Assembled:** the file shows the pieces in place, not laid out for printing.

## Wording to draft
1. **Two versions.** Name them (the user's words: "upside down" and "right side up") and say when to pick which. Upside down is made for single-object art, whose lines are one continuous piece; each separate island of lines is a loose piece to insert.
2. **Output model, upside down** (recommended, from the example):
   - **Lines:** the drawn line shape, z = B − d to B + C. Their visible part is the same as the right-side-up version's.
   - **Base:** z = 0 to B, outline and hole filling as today, with **pockets** from z = B − d to B: the line shape **grown by the clearance**. The clearance comes out of the base, so the lines keep their drawn width, as "Thicken thin lines" takes its extra width from the base. A base strip narrower than twice the clearance between two lines disappears from the pocket layer.
   - Where a line runs along the piece's outer edge, its pocket opens onto the side, as in the example.
   - Still solids only, straight extrusions only. The base is now two extrusions stacked (0 to B − d, then B − d to B with the pockets cut out), fused into one solid.
   - Alternative to mention, not recommended: keep the pockets at the drawn size and narrow the lines' inlay instead. It hides the gap at the base's top face, but a thin line's inlay can vanish.
3. **Outputs, upside down:**
   - **3MF:** both pieces turned over (rotated 180° about the X axis), each centred on its own plate: plate 1 `Base` (white, extruder 1), plate 2 `Lines` (black, extruder 2). Bambu Studio and Orca read plates from a 3MF. **Check whether the current PrusaSlicer reads more than one bed from a 3MF.** If it doesn't, the Prusa download is two 3MF files, one per piece (recommended fallback); ask the user. The user's example slicer files (needed by task 53) settle this: if the Prusa example holds two beds, so does ours.
   - **STEP:** assembled, as the example: `Base` and `Lines` components, lines seated in their pockets, z up, bodies grouped and numbered as today.
4. **Controls, upside down only:**
   - **Line art clearance:** default 0.1 mm. Proposed range 0.05–0.30 mm, step 0.01; confirm with the user.
   - **Inlay depth:** at most B/2. Proposed minimum 0.2 mm, step 0.1, default 0.6 mm (the example), lowered to B/2 when B is smaller. Lowering B lowers the depth with it. Confirm with the user.
   - Everything else is as the right-side-up version.
5. **The choice:**
   - Shown after upload, after the file's checks (a refused file is never asked), before the pre-screen.
   - Saved with the project. A saved project opens on its model, never back at the choice.
   - **A way back (set by the user, 2026-12-16):** the model page names the version and links back to the choice, as **Change brightness threshold** links back to the pre-screen. Switching keeps the file and the shared settings; the upside-down sliders keep their values for when the user switches back.
6. **Saved projects:** the version and both slider values are saved. Projects saved before this open as right side up.
7. **Known limits:**
   - Many small line islands mean many loose pieces. The piece count (see **Piece count**) shows how many.
   - The base prints face down, so each pocket's floor is a bridge: a wide line means a long bridge.
   - The fit depends on the printer. The clearance slider is there for that.
8. **Piece count and note** (set by the user, 2026-12-16): how many **black pieces** (line pieces) the upside-down version prints, counted from the SVG itself, before any model is built: after flattening, only what is visible on top counts (the effective black objects), and black shapes that touch or overlap make one piece. The base isn't counted. The count equals the STEP's `Lines` bodies. The repo's `fixtures/dragonite/dragonite-colored.svg` gives **5**, as the user's example STEP has five line bodies (set by the user, 2026-12-16; checked with `acrylic_export`, suggested roles).
   - **At the choice:** shown with the upside-down option, beside a prominent note that this version is optimised for single-object art.
   - **On the model page:** shown again with the same note, less prominent. It updates when a setting changes the count.
   - **Before the pre-screen,** an SVG with more than two colours has only suggested roles: the count at the choice uses them, and the model page's count uses the roles the user chose.
9. **Preview views** (set by the user, 2026-12-16): for the upside-down version, the **3D** tab has a toggle between **Assembled** and **Exploded**.
   - **Assembled:** the pieces in place, as the STEP has them. The default.
   - **Exploded:** the lines lifted out of the base and set beside it, side by side, keeping their arrangement. Everything stays right side up, so the user doesn't have to turn the view around to see the painted face. This differs from the 3MF on purpose: the 3MF turns each piece over for printing, the preview doesn't.
   - **No toggle for the right-side-up version:** it is one piece stack, shown right side up as today.

## Deliverables
- The drafted wording, shown to the user, then written once approved.
- Each decision the user makes, recorded in the spec's own style (set by the user, date).

## Acceptance
- The acrylic spec describes both versions: the model, outputs, controls, the choice, saved projects and known limits.
- The open points above (pocket side, PrusaSlicer plates, slider ranges) each have the user's answer in the spec.
- The way back to the choice, the piece count with its note, and the two preview views are in the spec as the user set them.
- The user has approved the final text; nothing about the right-side-up version changed.
