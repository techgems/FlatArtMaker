<script lang="ts">
  import type { Controls } from '../controls.svelte';
  import { LIMITS } from '../utils/limits';
  import NumberField from './NumberField.svelte';

  let { controls }: { controls: Controls } = $props();
</script>

<details>
  <summary>Advanced</summary>
  <div class="fields">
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
    <label class="toggle">
      <input
        type="checkbox"
        checked={controls.fillBaseHoles}
        disabled={controls.noBase}
        onchange={(event) => controls.setFillBaseHoles(event.currentTarget.checked)}
      />
      Fill holes in base
    </label>
    {#if controls.noBase}
      <p class="hint">No base (B = 0), so there are no holes to fill.</p>
    {/if}
  </div>
</details>

<style>
  summary {
    cursor: pointer;
    font-weight: 600;
  }

  .fields {
    display: grid;
    gap: 0.75rem;
    padding-top: 0.75rem;
  }

  .toggle {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    font-size: 0.9rem;
  }

  .hint {
    margin: 0;
    font-size: 0.8rem;
    color: var(--color-muted);
  }
</style>
