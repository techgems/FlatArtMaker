<script lang="ts">
  import { Label } from '$shared/ui/label/index.js';
  import { getAcrylicSession } from '../../acrylic-session';
  import { NumberField, SizeControl } from '../../controls';
  import { ACRYLIC_LIMITS, AcrylicControls } from '../acrylic-controls.svelte';

  const controls = new AcrylicControls(getAcrylicSession());
</script>

{#if controls.ready}
  <div class="grid gap-4">
    <section class="grid gap-3.5 border-b border-border pb-4">
      <NumberField
        label="Line height (C)"
        value={controls.lineHeight}
        limit={ACRYLIC_LIMITS.lineHeight}
        unit="mm"
        hint="How far the black lines stand above the base."
        onchange={(mm: number) => controls.setLineHeight(mm)}
      />
      <NumberField
        label="Base height (B)"
        value={controls.baseHeight}
        limit={ACRYLIC_LIMITS.baseHeight}
        unit="mm"
        hint="At least 1 mm: the base is what you paint."
        onchange={(mm: number) => controls.setBaseHeight(mm)}
      />
      <SizeControl {controls} />
    </section>
    <section class="grid gap-1.5 pb-4">
      <Label class="gap-1.5 font-normal">
        <input
          type="checkbox"
          class="size-4 accent-secondary focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
          checked={controls.fillBaseHoles}
          onchange={(event) => controls.setFillBaseHoles(event.currentTarget.checked)}
        />
        Fill holes in base
      </Label>
      <p class="m-0 text-xs text-muted-foreground">
        Puts the base under areas inside the lines that are empty in the art.
      </p>
    </section>
  </div>
{/if}
