<script lang="ts">
  import { getAcrylicSession } from '../../acrylic-session';
  import { NumberField, SizeControl } from '../../controls';
  import { ACRYLIC_LIMITS, ACRYLIC_SIZE, AcrylicControls } from '../acrylic-controls.svelte';

  const controls = new AcrylicControls(getAcrylicSession());
</script>

{#if controls.ready}
  <div class="grid gap-4">
    <!-- No "Fill holes in base": acrylic always fills them (withFixedSettings). -->
    <section class="grid gap-3.5 pb-4">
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
      <!-- Size is typed, not slid: X or Y, the other follows the art's aspect ratio. -->
      <SizeControl {controls} slider={false} limit={ACRYLIC_SIZE} />
    </section>
  </div>
{/if}
