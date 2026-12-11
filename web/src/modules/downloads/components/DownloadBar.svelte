<script lang="ts">
  import LoaderCircleIcon from '@lucide/svelte/icons/loader-circle';
  import { Button } from '$shared/ui/button/index.js';
  import * as Select from '$shared/ui/select/index.js';
  import { Downloads, type DownloadSource } from '../downloads.svelte';
  import { SLICERS } from '../utils/slicer-choice';

  interface Props {
    /** The open project's session; fixed for the bar's life. */
    source: DownloadSource;
    /**
     * The model is current. Pending settings would be missed by an export
     * started now.
     */
    ready: boolean;
    /** Offer the SVG download (flat art; not an acrylic SVG project). */
    svg?: boolean;
  }

  let { source, ready, svg = false }: Props = $props();

  // svelte-ignore state_referenced_locally
  const downloads = new Downloads(source);
  const id = $props.id();

  const disabled = $derived(!ready || downloads.working !== null);
  const slicerLabel = $derived(SLICERS.find((s) => s.id === downloads.slicer)?.label ?? '');
</script>

<div class="flex flex-wrap items-center gap-2">
  <label id="{id}-slicer-label" for="{id}-slicer" class="sr-only">Slicer</label>
  <Select.Root
    type="single"
    value={downloads.slicer}
    onValueChange={(value: string) => {
      const choice = SLICERS.find((s) => s.id === value);
      if (choice) downloads.setSlicer(choice.id);
    }}
  >
    <Select.Trigger id="{id}-slicer" aria-labelledby="{id}-slicer-label">
      {slicerLabel}
    </Select.Trigger>
    <Select.Content>
      {#each SLICERS as slicer (slicer.id)}
        <Select.Item value={slicer.id} label={slicer.label} />
      {/each}
    </Select.Content>
  </Select.Root>
  <Button {disabled} onclick={() => void downloads.download('3mf')}>
    {#if downloads.working === '3mf'}
      <LoaderCircleIcon class="animate-spin" aria-hidden="true" />
    {/if}
    Download 3MF
  </Button>
  <Button variant="outline" {disabled} onclick={() => void downloads.download('step')}>
    {#if downloads.working === 'step'}
      <LoaderCircleIcon class="animate-spin" aria-hidden="true" />
    {/if}
    Download STEP
  </Button>
  {#if svg}
    <Button variant="outline" {disabled} onclick={() => void downloads.download('svg')}>
      Download SVG
    </Button>
  {/if}
  <span class="sr-only" aria-live="polite">
    {downloads.working ? `Preparing the ${downloads.working.toUpperCase()} file…` : ''}
  </span>
  {#if downloads.error}
    <p class="basis-full text-sm text-destructive" role="alert">{downloads.error}</p>
  {/if}
</div>
