<script lang="ts">
  import MinusIcon from '@lucide/svelte/icons/minus';
  import PlusIcon from '@lucide/svelte/icons/plus';
  import { Input } from '$shared/ui/input/index.js';
  import type { MappedPreview } from '../../engine';
  import type { ColourEditor } from '../editor.svelte';
  import { css, fromOklab } from '../utils/colour';
  import { members, nextMerge } from '../utils/similarity';
  import IconButton from './IconButton.svelte';

  interface Props {
    editor: ColourEditor;
    mapped: MappedPreview;
  }

  let { editor, mapped }: Props = $props();

  const tree = $derived(mapped.similarity);
  const merge = $derived(nextMerge(tree, editor.colourCount));
  const sides = $derived(
    merge?.joined.map((group) =>
      members(tree, group).flatMap((label) => {
        const detected = mapped.detected.colours[label];
        return detected ? [css(fromOklab(detected.colour))] : [];
      }),
    ) ?? [],
  );
</script>

<section class="grid gap-1.5" aria-labelledby="count-heading">
  <header class="flex items-center justify-between">
    <h3 id="count-heading" class="m-0 text-[0.95rem] font-semibold">Colour count</h3>
    <div class="flex gap-1">
      <IconButton
        label="Fewer colours"
        variant="outline"
        disabled={editor.colourCount <= 1}
        onclick={() => editor.setCount(editor.colourCount - 1)}
      >
        <MinusIcon />
      </IconButton>
      <Input
        type="number"
        class="h-8 w-14 px-1 text-center"
        aria-labelledby="count-heading"
        min="1"
        max={editor.detectedCount}
        value={editor.colourCount}
        onchange={(event: Event & { currentTarget: HTMLInputElement }) => {
          editor.setCount(event.currentTarget.valueAsNumber);
          event.currentTarget.value = String(editor.colourCount);
        }}
      />
      <IconButton
        label="More colours"
        variant="outline"
        disabled={editor.colourCount >= editor.detectedCount}
        onclick={() => editor.setCount(editor.colourCount + 1)}
      >
        <PlusIcon />
      </IconButton>
    </div>
  </header>
  <p class="m-0 flex flex-wrap items-center gap-1 text-sm text-muted-foreground">
    {editor.detectedCount === 1 ? '1 colour' : `${editor.detectedCount} colours`} detected. Lower the
    count to merge the most similar ones.
  </p>
  {#if merge}
    <p class="m-0 flex flex-wrap items-center gap-1 text-sm">
      At {editor.colourCount - 1}, these merge:
      {#each sides as side, i (i)}
        <span class="inline-flex gap-0.5">
          {#each side as colour, k (k)}<span
              class="size-4 rounded-full border border-border"
              style:background={colour}
            ></span>{/each}
        </span>
        {#if i === 0}+{/if}
      {/each}
      <span class="text-muted-foreground">(ΔE {merge.distance.toFixed(1)})</span>
    </p>
  {/if}
  <p class="m-0 flex flex-wrap items-center gap-1 text-sm text-muted-foreground">
    Changing the count redoes the automatic mapping; your edits apply on top.
  </p>
</section>
