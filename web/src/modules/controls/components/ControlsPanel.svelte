<script lang="ts">
  import { getSession } from '../../session';
  import { Controls } from '../controls.svelte';
  import { LIMITS } from '../utils/limits';
  import AdvancedSection from './AdvancedSection.svelte';
  import NumberField from './NumberField.svelte';
  import SizeControl from './SizeControl.svelte';

  const controls = new Controls(getSession());
</script>

{#if controls.ready}
  <div class="grid gap-4">
    <section class="grid gap-3.5 border-b border-border pb-4">
      <NumberField
        label="Colour layer height (C)"
        value={controls.colourHeight}
        limit={LIMITS.colourHeight}
        unit="mm"
        onchange={(mm: number) => controls.setColourHeight(mm)}
      />
      <NumberField
        label="Base height (B)"
        value={controls.baseHeight}
        limit={LIMITS.baseHeight}
        unit="mm"
        hint={controls.noBase ? 'No base: the colours start at 0.' : undefined}
        onchange={(mm: number) => controls.setBaseHeight(mm)}
      />
      <SizeControl {controls} />
    </section>
    <section class="grid gap-3.5 pb-4">
      <AdvancedSection {controls} />
    </section>
  </div>
{/if}
