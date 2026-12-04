<script lang="ts">
  import { Button } from '$shared/ui/button/index.js';
  import { coverage } from '../../colours';
  import type { MappedPreview, Rgb } from '../../engine';
  import type { AreaMenu, ColourEditor } from '../editor.svelte';
  import Chip from './Chip.svelte';
  import ColourForm from './ColourForm.svelte';

  interface Props {
    editor: ColourEditor;
    menu: AreaMenu;
    mapped: MappedPreview;
  }

  let { editor, menu, mapped }: Props = $props();

  const rows = $derived(coverage(mapped));
  const current = $derived(mapped.labels[menu.cell.y * mapped.width + menu.cell.x]);

  /** Keeps the menu inside the canvas: beside the click, flipped near the edges. */
  function place(panel: HTMLElement): void {
    const parent = panel.offsetParent;
    if (!(parent instanceof HTMLElement)) return;
    const gap = 10;
    const fitsRight = menu.x + gap + panel.offsetWidth <= parent.clientWidth;
    const fitsBelow = menu.y + gap + panel.offsetHeight <= parent.clientHeight;
    const left = fitsRight ? menu.x + gap : menu.x - gap - panel.offsetWidth;
    const top = fitsBelow ? menu.y + gap : menu.y - gap - panel.offsetHeight;
    panel.style.left = `${Math.max(4, left)}px`;
    panel.style.top = `${Math.max(4, top)}px`;
  }

  function focusFirst(panel: HTMLElement): void {
    panel.querySelector<HTMLButtonElement>('button[aria-pressed="false"], button')?.focus();
  }
</script>

<!--
  Kept custom rather than a shadcn Popover: it opens at a click point inside
  the canvas (no anchor element), stays open while the art is panned under it,
  and holds an inline form, so it is a small non-modal dialog, not a menu.
-->
<div
  class="absolute z-2 grid max-h-[70%] w-60 gap-1.5 overflow-y-auto rounded-lg border border-border bg-popover p-2.5 text-popover-foreground shadow-lg"
  role="dialog"
  aria-label="Colour of this area"
  {@attach place}
  {@attach focusFirst}
>
  <p class="m-0 text-xs text-muted-foreground">Colour of this area</p>
  <ul class="m-0 grid list-none grid-cols-2 gap-1 p-0">
    {#each rows as row (row.colour.id)}
      <li class="min-w-0">
        <Button
          type="button"
          variant="ghost"
          size="sm"
          class="h-auto w-full min-w-0 justify-start gap-1.5 px-1 py-0.5 text-xs aria-pressed:border-secondary"
          aria-pressed={row.colour.id === current}
          title={row.colour.name}
          onclick={() => editor.paint(menu.cell, row.colour.id)}
        >
          <Chip display={row.colour.display} slotNumber={row.slot} small />
          <span class="truncate">{row.colour.name}</span>
        </Button>
      </li>
    {/each}
  </ul>
  {#if editor.newColourIn === 'menu'}
    <ColourForm
      label="New colour"
      onconfirm={(display: Rgb) => editor.paintNew(menu.cell, display)}
      oncancel={() => (editor.newColourIn = null)}
    />
  {:else}
    <div class="border-t border-border pt-1">
      <Button
        type="button"
        variant="ghost"
        size="sm"
        class="w-full justify-start px-1"
        onclick={() => (editor.newColourIn = 'menu')}
      >
        + New colour…
      </Button>
    </div>
  {/if}
</div>
