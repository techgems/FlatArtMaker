<script lang="ts">
  import ChevronRightIcon from '@lucide/svelte/icons/chevron-right';
  import * as Collapsible from '$shared/ui/collapsible/index.js';
  import { Label } from '$shared/ui/label/index.js';
  import type { Controls } from '../controls.svelte';
  import { LIMITS } from '../utils/limits';
  import NumberField from './NumberField.svelte';

  let { controls }: { controls: Controls } = $props();
</script>

<Collapsible.Root>
  <Collapsible.Trigger
    class="group inline-flex items-center gap-1 rounded-md font-semibold outline-none focus-visible:ring-3 focus-visible:ring-ring/50"
  >
    <ChevronRightIcon
      class="size-4 text-muted-foreground transition-transform group-aria-expanded:rotate-90"
      aria-hidden="true"
    />
    Advanced
  </Collapsible.Trigger>
  <Collapsible.Content class="grid gap-3 pt-3">
    {#if controls.detectedCount !== null}
      <NumberField
        label="Output colours"
        value={controls.outputColours}
        limit={controls.outputColoursLimit}
        hint="Lower it to merge the most similar colours; also set in Edit colours."
        onchange={(value: number) => controls.setOutputColours(value)}
      />
    {/if}
    <NumberField
      label="Curve tolerance (mesh only)"
      value={controls.curveTolerance}
      limit={LIMITS.curveTolerance}
      unit="mm"
      onchange={(mm: number) => controls.setCurveTolerance(mm)}
    />
    <Label class="gap-1.5 font-normal">
      <input
        type="checkbox"
        class="size-4 accent-secondary focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
        checked={controls.fillBaseHoles}
        disabled={controls.noBase}
        onchange={(event) => controls.setFillBaseHoles(event.currentTarget.checked)}
      />
      Fill holes in base
    </Label>
    {#if controls.noBase}
      <p class="text-xs text-muted-foreground">No base (B = 0), so there are no holes to fill.</p>
    {/if}
  </Collapsible.Content>
</Collapsible.Root>
