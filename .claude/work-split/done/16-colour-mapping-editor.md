# 16: Colour-mapping editor

**Completed:** 2026-11-16 · commit 182555b

**Depends on:** 06, 15 · **Spec:** Pipeline steps 3 and 5, UI → Colour-mapping editor

## Goal
Build the "Edit colours" modal, laid out like MakerWorld's "Edit Color Details" dialog.

## Deliverables
- **Module:** `modules/colour-mapping` (own `components/`, `utils/`, state). The editor works on a draft copy of the edit log: Confirm commits it, Cancel throws it away.
- **Canvas:**
  - a checkerboard background, plus an optional overlay of the original image
  - zoom and pan
  - undo/redo and zoom groups in the bottom-left corner
  - hovering a mapping row highlights that colour's pixels
- **Colours in use:**
  - numbered chips (drag to reorder)
  - clicking a chip opens its details: picker, hex, eyedropper, name, base, delete with a reassignment target
  - **+** to add, the brush to toggle paint mode, and an n / 16 counter
- **Mapping:** a two-column grid of detected circle → output chip, a target picker with "+ New colour", "Reset mapping", and "Pin a missed colour".
- **Colour count and similarity:** the user picks how many colours they want (1–16) in the modal. Detected tones are grouped by `MappedColours.similarity`, so similar tones (two purples) sit together, and the modal previews which group merges next if the count drops (`SimilarityTree::next_merge`).
- **Paint mode:** hover outlines the area, click paints it, shift-drag paints several. Esc or B toggles paint mode.
- **Keyboard:** Ctrl+Z / Ctrl+Shift+Z. **Inline warnings:** an empty output colour, thin features, the 16-colour limit.

## Acceptance
- All Svelte files pass `svelte-autofixer`.
- Vitest covers the draft log: Confirm and Cancel, and undo/redo.
- **A manual check on Jolteon:**
  - remap a detected colour
  - paint one area
  - add a colour
  - reorder slots

  The 3MF reflects every change.

## Outcome (2026-11-16)
- **Done:**
  - the editor on a draft log (Confirm and Cancel), canvas zoom and pan, undo/redo
  - mapping grid, colour count with the next-merge preview, chips with drag to reorder
  - paint mode, the eyedropper pin, and adding colours
  - Vitest covers Confirm, Cancel and undo/redo.
- **Changed at the user's request:**
  - Clicking a chip opens a popover with only Change colour and Delete. Delete has a trash icon and moves the colour's areas to the nearest remaining colour.
  - Names are always the automatic ones, so there's no rename. There's also no base-colour picker in the chip.
  - The original-image overlay ("Show original") was dropped.
- **Also in this work:**
  - Opening a project shows the workspace at once; the colours, then the outputs, load in each panel.
  - "← My projects" and the browser's Back return to the project list.
  - Fixed the 3D preview rebuilding in an endless loop, which hung it on detailed images.
- **Gaps:**
  - The thin-feature warning isn't shown in the editor.
  - Shift-drag painting and the eyedropper weren't tried by hand.
  - SPEC's chip-details text (Colour-mapping editor) still describes the old details panel.
