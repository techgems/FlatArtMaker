<script lang="ts">
  import type { ColourCoverage } from '../../colours';
  import type { OutputColourId } from '../../engine';
  import { MAX_COLOURS, type ColourEditor } from '../editor.svelte';
  import type { Rgb } from '../../engine';
  import Chip from './Chip.svelte';
  import ChipDetails from './ChipDetails.svelte';
  import ColourForm from './ColourForm.svelte';
  import Popover from './Popover.svelte';

  interface Props {
    editor: ColourEditor;
    rows: readonly ColourCoverage[];
  }

  let { editor, rows }: Props = $props();

  const colours = $derived(rows.map((r) => r.colour));
  const open = $derived(colours.find((c) => c.id === editor.selected) ?? null);
  let dragged: OutputColourId | null = null;

  function choose(id: OutputColourId): void {
    if (editor.selected === id) {
      editor.selected = null;
      return;
    }
    editor.selected = id;
  }

  /** Adds the colour confirmed in the New colour form. */
  function add(display: Rgb): void {
    editor.newColourIn = null;
    editor.addColour(display);
  }
</script>

<section class="in-use" aria-labelledby="in-use-heading">
  <header>
    <h3 id="in-use-heading">Colours in use</h3>
    <span class={['counter', editor.atLimit && 'full']}
      >{colours.length}{editor.limited ? ` / ${MAX_COLOURS}` : ''}</span
    >
    <span class="anchor">
      <button
        type="button"
        class="add"
        aria-label="Add a colour"
        aria-expanded={editor.newColourIn === 'panel'}
        disabled={editor.atLimit}
        onclick={() => (editor.newColourIn = editor.newColourIn === 'panel' ? null : 'panel')}
      >
        +
      </button>
      {#if editor.newColourIn === 'panel'}
        <Popover label="New colour" onclose={() => (editor.newColourIn = null)}>
          <ColourForm
            label="New colour"
            onconfirm={add}
            oncancel={() => (editor.newColourIn = null)}
          />
        </Popover>
      {/if}
    </span>
  </header>

  <ul class="chips">
    {#each rows as row (row.colour.id)}
      <li>
        <button
          type="button"
          class={['chip-button', editor.selected === row.colour.id && 'selected']}
          draggable="true"
          title={row.slot === null
            ? `${row.colour.name}: empty, so it takes no slot`
            : `${row.colour.name}: slot ${row.slot}`}
          aria-label={row.colour.name}
          onclick={() => choose(row.colour.id)}
          ondragstart={(event) => {
            dragged = row.colour.id;
            event.dataTransfer?.setData('text/plain', String(row.colour.id));
          }}
          ondragover={(event) => event.preventDefault()}
          ondrop={(event) => {
            event.preventDefault();
            if (dragged !== null && dragged !== row.colour.id) editor.move(dragged, row.colour.id);
            dragged = null;
          }}
        >
          <Chip display={row.colour.display} slot={row.slot} />
          <span class="name">{row.colour.name}</span>
        </button>
        {#if open?.id === row.colour.id}
          <Popover label={open.name} onclose={() => (editor.selected = null)}>
            <ChipDetails {editor} colour={open} {colours} />
          </Popover>
        {/if}
      </li>
    {/each}
    <li
      class="end"
      aria-hidden="true"
      ondragover={(event) => event.preventDefault()}
      ondrop={(event) => {
        event.preventDefault();
        if (dragged !== null) editor.move(dragged, null);
        dragged = null;
      }}
    ></li>
  </ul>
  <p class="note">Click a colour to change or delete it; drag to change the slot order.</p>
</section>

<style>
  .in-use {
    display: grid;
    gap: 0.5rem;
  }

  header {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  h3 {
    flex: 1;
    margin: 0;
    font-size: 0.95rem;
  }

  .counter {
    font-size: 0.85rem;
    color: var(--color-muted);
  }

  .full {
    color: var(--color-warning);
  }

  .anchor {
    display: inline-flex;
  }

  .add {
    width: 2rem;
    height: 1.8rem;
    padding: 0;
    font: inherit;
    font-weight: 700;
    color: inherit;
    cursor: pointer;
    background: var(--color-bg);
    border: 1px solid var(--color-border);
    border-radius: 4px;
  }

  .add[aria-expanded='true'] {
    border-color: var(--color-accent);
  }

  .add:disabled {
    cursor: default;
    opacity: 0.5;
  }

  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 0.4rem;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .chip-button {
    display: grid;
    justify-items: center;
    gap: 0.15rem;
    width: 4.2rem;
    padding: 0.3rem 0.2rem;
    font: inherit;
    color: inherit;
    cursor: pointer;
    background: none;
    border: 2px solid transparent;
    border-radius: var(--radius);
  }

  .selected {
    border-color: var(--color-accent);
  }

  .name {
    max-width: 100%;
    overflow: hidden;
    font-size: 0.7rem;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .end {
    flex: 1;
    min-width: 1rem;
  }

  .note {
    margin: 0;
    font-size: 0.8rem;
    color: var(--color-muted);
  }
</style>
