<script lang="ts">
  import { paintLabels } from '../../preview-2d';
  import { CanvasView } from '../canvas-view.svelte';
  import type { ColourEditor } from '../editor.svelte';
  import { sampleImage, type ImageSampler } from '../utils/image-sampler';
  import { outline, regionAt } from '../utils/region';
  import AreaMenu from './AreaMenu.svelte';

  interface Props {
    editor: ColourEditor;
    imageUrl: string | null;
  }

  let { editor, imageUrl }: Props = $props();

  const view = new CanvasView();
  const mapped = $derived(editor.preview?.mapped ?? null);

  // Pointer bookkeeping; nothing here is shown, so none of it is reactive.
  let sampler: ImageSampler | null = null;
  let drag: {
    lastX: number;
    lastY: number;
    moved: boolean;
    painting: boolean;
    /** Cells inside areas this shift-drag has already painted. */
    painted: Uint8Array;
  } | null = null;
  /** The last area found under the pointer, reused while the pointer stays in it. */
  let region: { labels: Uint16Array; mask: Uint8Array } | null = null;

  function areaAt(index: number): Uint8Array | null {
    if (mapped === null) return null;
    if (region && region.labels === mapped.labels && region.mask[index] === 1) return region.mask;
    const mask = regionAt(mapped, index);
    region = mask && { labels: mapped.labels, mask };
    return mask;
  }

  function pointIn(event: PointerEvent | WheelEvent): { px: number; py: number } {
    const rect = (event.currentTarget as HTMLElement).getBoundingClientRect();
    return { px: event.clientX - rect.left, py: event.clientY - rect.top };
  }

  function cellOf(event: PointerEvent): { x: number; y: number; index: number } | null {
    if (mapped === null) return null;
    const { px, py } = pointIn(event);
    const cell = view.cellAt(px, py, mapped.width, mapped.height);
    return cell && { ...cell, index: cell.y * mapped.width + cell.x };
  }

  /** Shift-drag: repaints each area passed over with the last colour used, once per stroke. */
  function paintUnder(event: PointerEvent): void {
    const cell = cellOf(event);
    if (cell === null || mapped === null || drag === null) return;
    if (drag.painted[cell.index] === 1 || mapped.labels[cell.index] === editor.paintColour) return;
    const mask = areaAt(cell.index);
    if (mask === null) return;
    mask.forEach((inside, i) => {
      if (inside === 1 && drag) drag.painted[i] = 1;
    });
    editor.paint(cell);
  }

  /** A click picks a colour with the eyedropper, or opens the clicked area's colour menu. */
  function click(event: PointerEvent): void {
    const cell = cellOf(event);
    if (cell === null) {
      editor.menu = null;
      return;
    }
    if (editor.eyedropper !== null) {
      const colour = sampler?.at(cell.x, cell.y);
      if (colour) editor.pick(colour);
    } else if (mapped && mapped.labels[cell.index] !== mapped.outside) {
      const { px, py } = pointIn(event);
      editor.openMenu({ cell, x: px, y: py });
    } else {
      editor.menu = null;
    }
  }

  function onpointerdown(event: PointerEvent): void {
    if (event.button !== 0 || mapped === null) return;
    try {
      (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
    } catch {
      // A synthetic pointer can't be captured; dragging still works inside the canvas.
    }
    const painting = event.shiftKey && editor.paintColour !== null && editor.eyedropper === null;
    drag = {
      lastX: event.clientX,
      lastY: event.clientY,
      moved: false,
      painting,
      painted: new Uint8Array(mapped.labels.length),
    };
    if (painting) paintUnder(event);
  }

  function onpointermove(event: PointerEvent): void {
    view.hover = cellOf(event)?.index ?? null;
    if (drag === null) return;
    if (drag.painting) {
      paintUnder(event);
      return;
    }
    const [dx, dy] = [event.clientX - drag.lastX, event.clientY - drag.lastY];
    if (!drag.moved && Math.hypot(dx, dy) < 3) return;
    drag.moved = true;
    drag.lastX = event.clientX;
    drag.lastY = event.clientY;
    view.pan(dx, dy);
  }

  function onpointerup(event: PointerEvent): void {
    if (drag && !drag.moved && !drag.painting) click(event);
    drag = null;
  }

  /** Wheel zoom; added by hand so it can stop the page scrolling. */
  function wheel(viewport: HTMLElement): () => void {
    const onwheel = (event: WheelEvent): void => {
      event.preventDefault();
      const { px, py } = pointIn(event);
      view.zoomAt(event.deltaY < 0 ? 1.15 : 1 / 1.15, px, py);
    };
    viewport.addEventListener('wheel', onwheel, { passive: false });
    return () => viewport.removeEventListener('wheel', onwheel);
  }

  /**
   * Fits the image to the viewport, again whenever the viewport resizes
   * (the dialog settles its layout after opening), until the user zooms
   * or pans.
   */
  function keepFitted(viewport: HTMLElement): () => void {
    const observer = new ResizeObserver(() => {
      if (view.moved || mapped === null) return;
      view.fit(viewport.clientWidth, viewport.clientHeight, mapped.width, mapped.height);
    });
    observer.observe(viewport);
    return () => observer.disconnect();
  }

  function zoomCentre(viewport: HTMLElement | undefined, factor: number): void {
    if (viewport) view.zoomAt(factor, viewport.clientWidth / 2, viewport.clientHeight / 2);
  }

  /** The result: the label map in its output colours. */
  function drawResult(canvas: HTMLCanvasElement): void {
    if (mapped === null) return;
    canvas.width = mapped.width;
    canvas.height = mapped.height;
    const rgba = paintLabels(mapped.labels, mapped.outside, mapped.palette);
    canvas.getContext('2d')?.putImageData(new ImageData(rgba, mapped.width, mapped.height), 0, 0);
  }

  // The area a click would recolour: the open menu's, else the one under the
  // pointer. `areaAt` returns the same mask while the pointer stays in one
  // area, so the overlay redraws only between areas.
  const paintArea = $derived.by(() => {
    if (mapped === null || editor.eyedropper !== null) return null;
    const menu = editor.menu;
    if (menu) return areaAt(menu.cell.y * mapped.width + menu.cell.x);
    return view.hover === null ? null : areaAt(view.hover);
  });

  /** Highlights: a hovered detected colour's pixels, and the area paint would fill. */
  function drawOverlay(canvas: HTMLCanvasElement): void {
    if (mapped === null) return;
    const { width, height } = mapped;
    canvas.width = width;
    canvas.height = height;
    const pixels = new ImageData(width, height);
    const set = (i: number, rgba: [number, number, number, number]): void =>
      pixels.data.set(rgba, i * 4);
    const detected = editor.detected;
    const highlight = editor.hoverDetected;
    if (detected && highlight !== null) {
      detected.forEach((label, i) => {
        if (label === highlight) set(i, [255, 0, 200, 170]);
      });
    }
    const mask = paintArea;
    if (mask) {
      outline(mask, width).forEach((edge, i) => {
        if (edge === 1) set(i, [0, 120, 255, 255]);
        else if (mask[i] === 1) set(i, [0, 120, 255, 60]);
      });
    }
    canvas.getContext('2d')?.putImageData(pixels, 0, 0);
  }

  /** The eyedropper samples the original image, decoded once per editor. */
  function loadSampler(): () => void {
    const url = imageUrl;
    let live = true;
    if (url !== null) {
      void sampleImage(url).then((loaded) => {
        if (live) sampler = loaded;
      });
    }
    return () => {
      live = false;
    };
  }

  // Only the zoom buttons use it, so it needn't be reactive.
  let viewport: HTMLElement | undefined;
</script>

<div class="canvas">
  <div
    {@attach (element: HTMLElement) => {
      viewport = element;
    }}
    {@attach loadSampler}
    class={['viewport', editor.eyedropper && 'picking']}
    role="application"
    aria-label="Colour editor canvas: drag to pan, wheel to zoom"
    {onpointerdown}
    {onpointermove}
    {onpointerup}
    onpointerleave={() => (view.hover = null)}
    {@attach wheel}
    {@attach keepFitted}
  >
    {#if mapped}
      <div
        class="layer"
        style:width="{mapped.width}px"
        style:height="{mapped.height}px"
        style:transform="translate({view.x}px, {view.y}px) scale({view.scale})"
      >
        <canvas {@attach drawResult}></canvas>
        <canvas class="overlay" {@attach drawOverlay}></canvas>
      </div>
    {/if}
  </div>

  {#if editor.eyedropper}
    <p class="hint">Click the image to pick a colour. Esc cancels.</p>
  {:else}
    <p class="hint">
      Click an area to change its colour.{#if editor.paintColour !== null}
        Shift-drag repaints areas with the last colour.{/if}
    </p>
  {/if}

  {#if editor.menu && mapped}
    <AreaMenu {editor} menu={editor.menu} {mapped} />
  {/if}

  <div class="controls">
    <div class="group" role="group" aria-label="History">
      <button type="button" disabled={!editor.canUndo} onclick={() => editor.undo()}> Undo </button>
      <button type="button" disabled={!editor.canRedo} onclick={() => editor.redo()}> Redo </button>
    </div>
    <div class="group" role="group" aria-label="Zoom">
      <button type="button" aria-label="Zoom out" onclick={() => zoomCentre(viewport, 1 / 1.25)}>
        −
      </button>
      <button type="button" aria-label="Zoom in" onclick={() => zoomCentre(viewport, 1.25)}>
        +
      </button>
      <button
        type="button"
        onclick={() =>
          viewport &&
          mapped &&
          view.fit(viewport.clientWidth, viewport.clientHeight, mapped.width, mapped.height)}
      >
        Fit
      </button>
    </div>
  </div>
</div>

<style>
  .canvas {
    position: relative;
    min-width: 0;
    min-height: 0;
    overflow: hidden;
    border-radius: var(--radius);
  }

  .viewport {
    position: absolute;
    inset: 0;
    overflow: hidden;
    cursor: pointer;
    touch-action: none;
    background: repeating-conic-gradient(var(--color-check) 0 25%, var(--color-surface) 0 50%) 0 0 /
      20px 20px;
  }

  .picking {
    cursor: crosshair;
  }

  .layer {
    position: absolute;
    top: 0;
    left: 0;
    transform-origin: 0 0;
  }

  .layer > canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    image-rendering: pixelated;
  }

  .hint {
    position: absolute;
    top: 0.5rem;
    right: 0.5rem;
    max-width: 50%;
    margin: 0;
    padding: 0.25rem 0.5rem;
    font-size: 0.85rem;
    background: var(--color-surface);
    border-radius: var(--radius);
  }

  .controls {
    position: absolute;
    bottom: 0.5rem;
    left: 0.5rem;
    display: flex;
    gap: 0.5rem;
  }

  .group {
    display: flex;
    overflow: hidden;
    background: var(--color-surface);
    border: 1px solid var(--color-border);
    border-radius: var(--radius);
  }

  .group button {
    min-width: 2.2rem;
    padding: 0.35rem 0.6rem;
    font: inherit;
    color: inherit;
    cursor: pointer;
    background: none;
    border: none;
  }

  .group button + button {
    border-left: 1px solid var(--color-border);
  }

  .group button:disabled {
    cursor: default;
    opacity: 0.4;
  }
</style>
