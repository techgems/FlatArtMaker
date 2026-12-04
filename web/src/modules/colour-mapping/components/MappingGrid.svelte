<script lang="ts">
  import { Button } from '$shared/ui/button/index.js';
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
  }

  let { editor, mapped, rows }: Props = $props();

  const total = $derived(mapped.detected.colours.reduce((sum, c) => sum + c.pixels, 0) || 1);

  /**
   * Detected colours grouped by similarity at the current count, so similar
   * tones sit together; groups and their members by coverage.
   */
  const sections = $derived.by(() => {
    const pixels = (label: number): number => mapped.detected.colours[label]?.pixels ?? 0;
    return groups(mapped.similarity, editor.colourCount)
      .map((labels) => [...labels].sort((a, b) => pixels(b) - pixels(a)))
      .sort((a, b) => b.reduce((s, l) => s + pixels(l), 0) - a.reduce((s, l) => s + pixels(l), 0));
  });

  const rowOf = (id: number): ColourCoverage | undefined => rows.find((r) => r.colour.id === id);

  function map(detected: Oklab, output: number): void {
    editor.apply({ op: 'map', detected, output });
    editor.targetFor = null;
  }

  function mapToNew(detected: Oklab): void {
    map(detected, editor.addColour(fromOklab(detected)));
  }
</script>

<section class="grid gap-2" aria-labelledby="mapping-heading">
  <header class="flex flex-wrap items-center gap-2">
    <h3 id="mapping-heading" class="m-0 flex-1 text-[0.95rem] font-semibold">Mapping</h3>
    <label class="flex items-center gap-1 text-[0.8rem] text-muted-foreground">
      <input type="checkbox" class="accent-secondary" bind:checked={editor.resetClearsPaint} />
      and clear painted areas
    </label>
    <Button
      type="button"
      variant="outline"
      size="sm"
      onclick={() => editor.apply({ op: 'resetMapping', clear_paint: editor.resetClearsPaint })}
    >
      Reset mapping
    </Button>
  </header>

  {#each sections as section, s (s)}
    <ul
      class="m-0 grid list-none grid-cols-2 gap-1 rounded-lg border border-dashed border-border p-1"
    >
      {#each section as label (label)}
        {@const detected = mapped.detected.colours[label]}
        {@const target = rowOf(mapped.mapping.targets[label] ?? -1)}
        {#if detected}
          <li
            class={[
              'flex min-w-0 items-center gap-1 rounded-sm p-0.5',
              editor.hoverDetected === label && 'bg-muted',
            ]}
            onpointerenter={() => (editor.hoverDetected = label)}
            onpointerleave={() => (editor.hoverDetected = null)}
          >
            <!-- The swatch shows the detected colour: data, not theme. -->
            <span
              class="size-6 flex-none rounded-full border border-border"
              style:background={css(fromOklab(detected.colour))}
              title="{((detected.pixels / total) * 100).toFixed(1)}% of the art"
            ></span>
            <span class="text-muted-foreground" aria-hidden="true">→</span>
            <Button
              type="button"
              variant="outline"
              size="xs"
              class="h-auto min-h-6 min-w-0 shrink rounded-full px-1.5 py-0.5 aria-expanded:border-secondary"
              aria-expanded={editor.targetFor === label}
              aria-label="Detected colour {label + 1} prints as {target?.colour.name ?? 'nothing'}"
              onclick={() => (editor.targetFor = editor.targetFor === label ? null : label)}
            >
              {#if target}
                <Chip display={target.colour.display} slotNumber={target.slot} small />
                <span class="truncate">{target.colour.name}</span>
              {/if}
            </Button>
          </li>
          {#if editor.targetFor === label}
            <li
              class="col-span-full flex flex-wrap gap-1 rounded-lg border border-secondary bg-card p-1.5"
            >
              {#each rows as row (row.colour.id)}
                <Button
                  type="button"
                  variant="outline"
                  size="sm"
                  onclick={() => map(detected.colour, row.colour.id)}
                >
                  <Chip display={row.colour.display} slotNumber={row.slot} small />
                  {row.colour.name}
                </Button>
              {/each}
              <Button
                type="button"
                variant="outline"
                size="sm"
                onclick={() => mapToNew(detected.colour)}
              >
                + New colour
              </Button>
            </li>
          {/if}
        {/if}
      {/each}
    </ul>
  {/each}
</section>
