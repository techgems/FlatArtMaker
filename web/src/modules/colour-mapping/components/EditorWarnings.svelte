<script lang="ts">
  import type { ColourCoverage } from '../../colours';
  import type { DroppedEdit } from '../../engine';
  import { MAX_COLOURS, type ColourEditor } from '../editor.svelte';

  interface Props {
    editor: ColourEditor;
    rows: readonly ColourCoverage[];
    droppedEdits: readonly DroppedEdit[];
  }

  let { editor, rows, droppedEdits }: Props = $props();

  const empty = $derived(rows.filter((r) => r.slot === null).map((r) => r.colour.name));
</script>

<ul class="warnings" aria-live="polite">
  {#each empty as name (name)}
    <li>{name} has nothing mapped or painted to it, so it’s left out of the files.</li>
  {/each}
  {#if editor.atLimit}
    <li>All {MAX_COLOURS} output colours are in use.</li>
  {/if}
  {#if droppedEdits.length > 0}
    <li>
      {droppedEdits.length === 1 ? '1 edit' : `${droppedEdits.length} edits`} couldn’t be applied and
      are skipped.
    </li>
  {/if}
  {#if editor.error}
    <li class="error">{editor.error}</li>
  {/if}
</ul>

<style>
  .warnings {
    display: grid;
    gap: 0.3rem;
    margin: 0;
    padding: 0;
    font-size: 0.85rem;
    color: var(--color-warning);
    list-style: none;
  }

  .warnings:empty {
    display: none;
  }

  .error {
    color: var(--color-danger);
  }
</style>
