<script lang="ts">
  import type { MappedPreview } from '../../engine';
  import { MAX_COLOURS, type ColourEditor } from '../editor.svelte';
  import { css, fromOklab } from '../utils/colour';
  import { members, nextMerge } from '../utils/similarity';

  interface Props {
    editor: ColourEditor;
    mapped: MappedPreview;
  }

  let { editor, mapped }: Props = $props();

  const tree = $derived(mapped.similarity);
  const distinct = $derived(tree.colours - tree.edgeTones);
  const merge = $derived(nextMerge(tree, editor.count));
  const sides = $derived(
    merge?.joined.map((group) =>
      members(tree, group).flatMap((label) => {
        const detected = mapped.detected.colours[label];
        return detected ? [css(fromOklab(detected.colour))] : [];
      }),
    ) ?? [],
  );
</script>

<section class="count" aria-labelledby="count-heading">
  <header>
    <h3 id="count-heading">Colour count</h3>
    <div class="stepper">
      <button
        type="button"
        aria-label="Fewer colours"
        disabled={editor.count <= 1}
        onclick={() => editor.setCount(editor.count - 1)}>−</button
      >
      <input
        type="number"
        aria-labelledby="count-heading"
        min="1"
        max={MAX_COLOURS}
        value={editor.count}
        onchange={(event) => {
          editor.setCount(event.currentTarget.valueAsNumber);
          event.currentTarget.value = String(editor.count);
        }}
      />
      <button
        type="button"
        aria-label="More colours"
        disabled={editor.count >= MAX_COLOURS}
        onclick={() => editor.setCount(editor.count + 1)}>+</button
      >
    </div>
  </header>
  {#if merge}
    <p class="preview">
      At {editor.count - 1}, these merge:
      {#each sides as side, i (i)}
        <span class="side">
          {#each side as colour, k (k)}<span class="dot" style:background={colour}></span>{/each}
        </span>
        {#if i === 0}+{/if}
      {/each}
      <span class="distance">(ΔE {merge.distance.toFixed(1)})</span>
    </p>
  {:else if editor.count > distinct}
    <p class="preview">
      Only {distinct} colours are distinct, so a lower count changes nothing until {distinct}.
    </p>
  {/if}
  <p class="note">Changing the count redoes the automatic mapping; your edits apply on top.</p>
</section>

<style>
  .count {
    display: grid;
    gap: 0.4rem;
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  h3 {
    margin: 0;
    font-size: 0.95rem;
  }

  .stepper {
    display: flex;
    gap: 0.25rem;
  }

  .stepper button,
  .stepper input {
    padding: 0.2rem 0.5rem;
    font: inherit;
    color: inherit;
    background: var(--color-bg);
    border: 1px solid var(--color-border);
    border-radius: 4px;
  }

  .stepper input {
    width: 3.5rem;
    text-align: center;
  }

  .preview,
  .note {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.3rem;
    margin: 0;
    font-size: 0.85rem;
  }

  .note,
  .distance {
    color: var(--color-muted);
  }

  .side {
    display: inline-flex;
    gap: 2px;
  }

  .dot {
    width: 1rem;
    height: 1rem;
    border: 1px solid var(--color-border);
    border-radius: 50%;
  }
</style>
