<script lang="ts">
  import type { ColourCoverage } from '../../colours';
  import type { MappedPreview, Oklab } from '../../engine';
  import type { ColourEditor } from '../editor.svelte';
  import { css, fromOklab } from '../utils/colour';
  import { groups } from '../utils/similarity';
  import Chip from './Chip.svelte';

  interface Props {
    editor: ColourEditor;
    mapped: MappedPreview;
    rows: readonly ColourCoverage[];
    /** Whether a missed colour can be pinned: images only, as an SVG has no missed colours. */
    pinnable: boolean;
  }

  let { editor, mapped, rows, pinnable }: Props = $props();

  const total = $derived(mapped.detected.colours.reduce((sum, c) => sum + c.pixels, 0) || 1);

  /**
   * Detected colours grouped by similarity at the current count, so similar
   * tones sit together; groups and their members by coverage.
   */
  const sections = $derived.by(() => {
    const pixels = (label: number): number => mapped.detected.colours[label]?.pixels ?? 0;
    return groups(mapped.similarity, editor.count)
      .map((labels) => [...labels].sort((a, b) => pixels(b) - pixels(a)))
      .sort((a, b) => b.reduce((s, l) => s + pixels(l), 0) - a.reduce((s, l) => s + pixels(l), 0));
  });

  const rowOf = (id: number): ColourCoverage | undefined => rows.find((r) => r.colour.id === id);

  function map(detected: Oklab, output: number): void {
    editor.apply({ op: 'map', detected, output });
    editor.targetFor = null;
  }

  function mapToNew(detected: Oklab): void {
    const id = editor.addColour(fromOklab(detected));
    if (id !== null) map(detected, id);
  }
</script>

<section class="mapping" aria-labelledby="mapping-heading">
  <header>
    <h3 id="mapping-heading">Mapping</h3>
    <label class="clear">
      <input type="checkbox" bind:checked={editor.resetClearsPaint} />
      and clear painted areas
    </label>
    <button
      type="button"
      onclick={() => editor.apply({ op: 'resetMapping', clear_paint: editor.resetClearsPaint })}
    >
      Reset mapping
    </button>
  </header>

  {#each sections as section, s (s)}
    <ul class="grid">
      {#each section as label (label)}
        {@const detected = mapped.detected.colours[label]}
        {@const target = rowOf(mapped.mapping.targets[label] ?? -1)}
        {#if detected}
          <li
            class={['cell', editor.hoverDetected === label && 'hovered']}
            onpointerenter={() => (editor.hoverDetected = label)}
            onpointerleave={() => (editor.hoverDetected = null)}
          >
            <span
              class="detected"
              style:background={css(fromOklab(detected.colour))}
              title="{((detected.pixels / total) * 100).toFixed(1)}% of the image"
            ></span>
            <span class="arrow" aria-hidden="true">→</span>
            <button
              type="button"
              class="target"
              aria-expanded={editor.targetFor === label}
              aria-label="Detected colour {label + 1} prints as {target?.colour.name ?? 'nothing'}"
              onclick={() => (editor.targetFor = editor.targetFor === label ? null : label)}
            >
              {#if target}
                <Chip display={target.colour.display} slot={target.slot} small />
                <span class="name">{target.colour.name}</span>
              {/if}
            </button>
          </li>
          {#if editor.targetFor === label}
            <li class="picker">
              {#each rows as row (row.colour.id)}
                <button type="button" onclick={() => map(detected.colour, row.colour.id)}>
                  <Chip display={row.colour.display} slot={row.slot} small />
                  {row.colour.name}
                </button>
              {/each}
              <button
                type="button"
                disabled={editor.atLimit}
                onclick={() => mapToNew(detected.colour)}
              >
                + New colour
              </button>
            </li>
          {/if}
        {/if}
      {/each}
    </ul>
  {/each}

  {#if pinnable}
    <button
      type="button"
      class="pin"
      aria-pressed={editor.eyedropper?.kind === 'pin'}
      onclick={() => (editor.eyedropper = { kind: 'pin' })}
    >
      Pin a missed colour (eyedropper)
    </button>
  {/if}
</section>

<style>
  .mapping {
    display: grid;
    gap: 0.5rem;
  }

  header {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
  }

  h3 {
    flex: 1;
    margin: 0;
    font-size: 0.95rem;
  }

  .clear {
    display: flex;
    align-items: center;
    gap: 0.25rem;
    font-size: 0.8rem;
    color: var(--color-muted);
  }

  .grid {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.3rem;
    margin: 0;
    padding: 0.3rem;
    list-style: none;
    border: 1px dashed var(--color-border);
    border-radius: var(--radius);
  }

  .cell {
    display: flex;
    align-items: center;
    gap: 0.3rem;
    min-width: 0;
    padding: 0.2rem;
    border-radius: 4px;
  }

  .hovered {
    background: var(--color-check);
  }

  .detected {
    flex: none;
    width: 1.5rem;
    height: 1.5rem;
    border: 1px solid var(--color-border);
    border-radius: 50%;
  }

  .arrow {
    color: var(--color-muted);
  }

  .target {
    display: flex;
    align-items: center;
    gap: 0.3rem;
    min-width: 0;
    padding: 0.1rem 0.3rem;
    font: inherit;
    font-size: 0.8rem;
    color: inherit;
    cursor: pointer;
    background: none;
    border: 1px solid var(--color-border);
    border-radius: 999px;
  }

  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .picker {
    display: flex;
    flex-wrap: wrap;
    grid-column: 1 / -1;
    gap: 0.3rem;
    padding: 0.4rem;
    background: var(--color-surface);
    border: 1px solid var(--color-accent);
    border-radius: var(--radius);
  }

  .picker button,
  header > button,
  .pin {
    display: flex;
    align-items: center;
    gap: 0.3rem;
    padding: 0.2rem 0.5rem;
    font: inherit;
    font-size: 0.85rem;
    color: inherit;
    cursor: pointer;
    background: var(--color-bg);
    border: 1px solid var(--color-border);
    border-radius: 4px;
  }

  .picker button:disabled {
    cursor: default;
    opacity: 0.5;
  }

  .pin {
    justify-self: start;
  }

  [aria-pressed='true'] {
    border-color: var(--color-accent);
  }
</style>
