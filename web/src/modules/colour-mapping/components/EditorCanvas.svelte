<script lang="ts">
  import MinusIcon from '@lucide/svelte/icons/minus';
  import PlusIcon from '@lucide/svelte/icons/plus';
  import { Button } from '$shared/ui/button/index.js';
  import { Separator } from '$shared/ui/separator/index.js';
  import { paintLabels } from '../../preview-2d';
  import { CanvasView } from '../canvas-view.svelte';
  import type { ColourEditor } from '../editor.svelte';
  import { outline, regionAt } from '../utils/region';
  import AreaMenu from './AreaMenu.svelte';
  import IconButton from './IconButton.svelte';

  interface Props {
    editor: ColourEditor;
  }

  let { editor }: Props = $props();

  const view = new CanvasView();
  const mapped = $derived(editor.preview?.mapped ?? null);

  // Pointer bookkeeping; nothing here is shown, so none of it is reactive.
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

  /** A click opens the clicked area's colour menu. */
  function click(event: PointerEvent): void {
    const cell = cellOf(event);
    if (cell === null) {
      editor.menu = null;
      return;
    }
    if (mapped && mapped.labels[cell.index] !== mapped.outside) {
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
    const painting = event.shiftKey && editor.paintColour !== null;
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
    if (mapped === null) return null;
    const menu = editor.menu;
    if (menu) return areaAt(menu.cell.y * mapped.width + menu.cell.x);
    return view.hover === null ? null : areaAt(view.hover);
  });

  /** Outlines take the theme's focus-ring colour; this blue stands in if it can't be read. */
  const FALLBACK_RING: readonly [number, number, number] = [0, 120, 255];
  // Read once per mount; the theme doesn't change while the editor is open.
  let ring: readonly [number, number, number] | null = null;

  /**
   * The theme's `--ring` as sRGB bytes, for drawing into pixel data. The
   * token is an `oklch()` value, so a 1×1 canvas does the conversion.
   */
  function ringOf(element: HTMLElement): readonly [number, number, number] {
    const colour = getComputedStyle(element).getPropertyValue('--ring').trim();
    const probe = document.createElement('canvas');
    probe.width = 1;
    probe.height = 1;
    const context = probe.getContext('2d', { willReadFrequently: true });
    if (colour === '' || context === null) return FALLBACK_RING;
    context.fillStyle = colour;
    context.fillRect(0, 0, 1, 1);
    const [r = 0, g = 0, b = 0] = context.getImageData(0, 0, 1, 1).data;
    return [r, g, b];
  }

  /** Highlights: a hovered detected colour's pixels, and the area paint would fill. */
  function drawOverlay(canvas: HTMLCanvasElement): void {
    if (mapped === null) return;
    ring ??= ringOf(canvas);
    const [r, g, b] = ring;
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
        if (edge === 1) set(i, [r, g, b, 255]);
        else if (mask[i] === 1) set(i, [r, g, b, 60]);
      });
    }
    canvas.getContext('2d')?.putImageData(pixels, 0, 0);
  }

  const groupClass =
    'flex overflow-hidden rounded-lg border border-border bg-card text-card-foreground';

  // Only the zoom buttons use it, so it needn't be reactive.
  let viewport: HTMLElement | undefined;
</script>

<div class="relative min-h-0 min-w-0 overflow-hidden rounded-lg">
  <div
    {@attach (element: HTMLElement) => {
      viewport = element;
    }}
    class="viewport"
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

  <p
    class="absolute top-2 right-2 m-0 max-w-1/2 rounded-lg bg-popover px-2 py-1 text-sm text-popover-foreground"
  >
    Click an area to change its colour.{#if editor.paintColour !== null}
      Shift-drag repaints areas with the last colour.{/if}
  </p>

  {#if editor.menu && mapped}
    <AreaMenu {editor} menu={editor.menu} {mapped} />
  {/if}

  <div class="absolute bottom-2 left-2 flex gap-2">
    <div class={groupClass} role="group" aria-label="History">
      <Button
        type="button"
        variant="ghost"
        class="rounded-none"
        disabled={!editor.canUndo}
        onclick={() => editor.undo()}>Undo</Button
      >
      <Separator orientation="vertical" />
      <Button
        type="button"
        variant="ghost"
        class="rounded-none"
        disabled={!editor.canRedo}
        onclick={() => editor.redo()}>Redo</Button
      >
    </div>
    <div class={groupClass} role="group" aria-label="Zoom">
      <IconButton
        label="Zoom out"
        size="icon"
        class="rounded-none"
        onclick={() => zoomCentre(viewport, 1 / 1.25)}
      >
        <MinusIcon />
      </IconButton>
      <Separator orientation="vertical" />
      <IconButton
        label="Zoom in"
        size="icon"
        class="rounded-none"
        onclick={() => zoomCentre(viewport, 1.25)}
      >
        <PlusIcon />
      </IconButton>
      <Separator orientation="vertical" />
      <Button
        type="button"
        variant="ghost"
        class="rounded-none"
        onclick={() =>
          viewport &&
          mapped &&
          view.fit(viewport.clientWidth, viewport.clientHeight, mapped.width, mapped.height)}
      >
        Fit
      </Button>
    </div>
  </div>
</div>

<style>
  .viewport {
    position: absolute;
    inset: 0;
    overflow: hidden;
    cursor: pointer;
    touch-action: none;
    /* Chrome behind transparent art: the neutral checkerboard pair. */
    background: repeating-conic-gradient(var(--check-a) 0 25%, var(--check-b) 0 50%) 0 0 / 20px 20px;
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
</style>
