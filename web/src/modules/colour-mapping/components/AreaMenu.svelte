<script lang="ts">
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

<div
  class="menu"
  role="dialog"
  aria-label="Colour of this area"
  {@attach place}
  {@attach focusFirst}
>
  <p class="title">Colour of this area</p>
  <ul>
    {#each rows as row (row.colour.id)}
      <li>
        <button
          type="button"
          aria-pressed={row.colour.id === current}
          title={row.colour.name}
          onclick={() => editor.paint(menu.cell, row.colour.id)}
        >
          <Chip display={row.colour.display} slot={row.slot} small />
          <span class="name">{row.colour.name}</span>
        </button>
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
    <button
      type="button"
      class="new"
      disabled={editor.atLimit}
      onclick={() => (editor.newColourIn = 'menu')}
    >
      {editor.atLimit ? 'All 16 colours are in use' : '+ New colour…'}
    </button>
  {/if}
</div>

<style>
  .menu {
    position: absolute;
    z-index: 2;
    display: grid;
    gap: 0.4rem;
    width: 15rem;
    max-height: 70%;
    overflow-y: auto;
    padding: 0.6rem;
    background: var(--color-surface);
    border: 1px solid var(--color-border);
    border-radius: var(--radius);
    box-shadow: 0 6px 24px rgb(0 0 0 / 0.25);
  }

  .title {
    margin: 0;
    font-size: 0.8rem;
    color: var(--color-muted);
  }

  ul {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.25rem;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  button {
    display: flex;
    align-items: center;
    gap: 0.35rem;
    width: 100%;
    min-width: 0;
    padding: 0.2rem 0.3rem;
    font: inherit;
    font-size: 0.8rem;
    color: inherit;
    text-align: left;
    cursor: pointer;
    background: none;
    border: 1px solid transparent;
    border-radius: 4px;
  }

  button:hover,
  button:focus-visible {
    border-color: var(--color-border);
  }

  [aria-pressed='true'] {
    border-color: var(--color-accent);
  }

  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .new {
    padding: 0.4rem 0.3rem;
    font-size: 0.85rem;
    border-top: 1px solid var(--color-border);
    border-radius: 0;
  }

  .new:disabled {
    cursor: default;
    color: var(--color-muted);
  }
</style>
