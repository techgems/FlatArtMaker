# 31: 3D preview backdrop and idle motion

**Completed:** 2026-12-05 · commit e8655e3

**Scope:** flat art applet (the 3D tab) · **Depends on:** 17, 28 · **Spec:** [`specs/flat-art.md`](../../../specs/flat-art.md) (UI, 3D tab), [`SPEC.md`](../../../SPEC.md) ("UI shell" theme)

## Goal
The 3D tab's background is the flat theme colour, near black, so the canvas looks like an image rather than something you can drag. Give it a grid and a slow idle camera pan so it reads as interactive, and stop the pan the moment the user touches it.

## Deliverables
- **Grid floor:**
  - A ground grid under the model, on the model's lowest plane (z up), larger than the model and fading to the background with distance so it has no hard edge.
  - Line colours come from theme tokens (resolved with `resolveThemeColour`), subtle but visible against `--background`. A slightly stronger line every fifth cell is welcome but not required.
  - The grid is in the scene, not in the model group, so it never changes `fit()` framing, the meshes, or any export.
  - The background is no longer a single flat colour: a soft vertical gradient or vignette from the theme tokens, so the view has depth. No new colours outside the theme.
- **Idle pan:**
  - Until the user interacts, the camera drifts slowly around the model (an orbit about the model's centre, roughly one turn per minute; tune by eye).
  - The first drag, scroll or touch on the canvas (the orbit controls' `start` event) stops it for good, until the next project or tab open, which starts a new view. It does not resume after a pause. The canvas takes no keyboard input, so keys neither orbit nor stop it.
  - Under `prefers-reduced-motion: reduce` there is no idle motion; the grid and backdrop still show.
  - Rendering stays on demand once idle motion has stopped. While it runs, it uses `requestAnimationFrame` and pauses when the tab or container isn't visible, so a hidden 3D tab costs nothing.
  - The first `show()` fits the camera as today; the pan starts from that framing. Later `show()` calls (slider changes) neither refit nor restart it.
- **Interface:** `MeshViewer` and `MeshViewerOptions` stay free of three.js types. Any new option is a plain value (hex colours, booleans). Anything three.js-specific stays in `three-mesh-viewer.ts`.
- **Isolation:** three.js is still imported only inside `three-mesh-viewer.ts`. The pan's timing and stop logic is a pure helper under `preview-3d/utils/` with its own tests.
- **Cleanup:** `dispose()` also frees the grid's geometry and materials and cancels any animation frame and listeners.

- **Hint caption:** a small "Drag to rotate · scroll to zoom" caption over the canvas, in `ModelView.svelte`. It fades out on the first interaction (the same event that stops the idle pan) and doesn't return. It is visible under reduced motion, with no fade animation there (it just disappears).

## Decisions (user, 2026-12-04)
- **Hint caption:** yes.
- **Grid look:** the floor grid, not a full-bleed screen-space grid. It moves with the camera and shows the orbit.

## Acceptance
- All Svelte files pass `svelte-autofixer`; `./ci.ps1` passes.
- In the built-in browser on Jolteon (B = 0 and B > 0):
  - The grid is visible under the model and fades out with distance; the background is not flat black.
  - The camera drifts on its own after the model appears, and stops at the first drag, scroll or touch, and stays stopped.
  - With `prefers-reduced-motion: reduce` emulated, nothing moves on its own.
  - The hint caption shows when the model appears and is gone after the first drag, scroll or touch.
  - Changing a slider still updates the model without the camera jumping or the pan restarting.
  - While idle motion runs, one frame costs under 16 ms of main-thread time; after it stops, the page does no rendering work until something changes.
  - A hidden 3D tab runs no animation frames.
  - After 20 tab switches there is still one canvas, no WebGL warnings and no growth in geometries or textures (`renderer.info`).
  - No console errors.
- The exported STEP, 3MF and SVG are byte-identical to before the change.

## Outcome (2026-12-04)
- **Done.** `./ci.ps1` passes (180 web tests, production build). `svelte-autofixer` reports no issues on `ModelView.svelte`.
- **How:**
  - Floor grid: a transparent shader plane in `three-mesh-viewer.ts` (shader source in `utils/grid-shader.ts`, round cell size from `utils/grid-cell.ts`), one minor line per cell and a stronger one every fifth, fading out three model widths from the centre.
  - Backdrop: a radial gradient from `--muted` to `--background` on `ModelView.svelte`; the canvas is transparent. `MeshViewerOptions.background` is replaced by `gridColour` (from `--muted-foreground`), `idlePan` and `onInteract`.
  - Idle pan: `utils/idle-pan.ts` (pure, tested) turns the camera one full turn per 60 s, driven by `requestAnimationFrame` only while the view is on screen and the page is visible.
  - Hint caption: `MeshPreview.interacted` flips on the first drag, scroll or touch; the caption fades out over 500 ms.
- **Checked in the built-in browser on Magikarp (not Jolteon):**
  - Grid visible and fading; background not flat black.
  - The camera drifts on its own; a drag stops it for good, and two screenshots six seconds apart were identical afterwards.
  - The hint shows, and is gone after the drag.
  - With `matchMedia` patched to reduced motion: no animation frames over 2 s, hint still shown.
  - After a base height change the model updated, with no refit or restart.
  - 20 tab switches: at most one canvas, no console warnings.
- **Not measured:** the 16 ms frame cost and `renderer.info` counts (the viewer doesn't expose them), B = 0 versus B > 0 on Jolteon, and touch input. The exports are untouched (no Rust or engine change).
