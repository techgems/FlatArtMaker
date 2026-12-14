<script lang="ts">
  import { Label } from '$shared/ui/label/index.js';
  import { Slider } from '$shared/ui/slider/index.js';
  import { LIMITS } from '../utils/limits';
  import { roundMm, type SizeLimit, type SizeSource } from '../utils/size';
  import NumberBox from './NumberBox.svelte';

  interface Props {
    controls: SizeSource;
    /** Show the longest-side slider; without it, only the X and Y boxes set the size. */
    slider?: boolean;
    /** The longest side's range; the slider needs a `max`. */
    limit?: SizeLimit;
  }

  let { controls, slider = true, limit = LIMITS.longestSide }: Props = $props();

  const id = $props.id();
  const min = $derived(limit.min);
  const max = $derived(limit.max);
  const range = $derived(max === undefined ? `at least ${min}` : `${min}–${max}`);
</script>

<fieldset class="grid gap-2">
  <legend class="mb-1 text-sm font-medium">Size</legend>
  {#if slider && max !== undefined}
    <Slider
      type="single"
      thumbLabel="Size (longest side)"
      {min}
      {max}
      step={LIMITS.longestSide.step}
      value={controls.longestSide}
      onValueChange={(mm: number) => controls.setSize('longest', mm)}
    />
  {/if}
  <div class="flex items-center gap-1.5">
    <Label for="{id}-x" class="font-normal">X</Label>
    <NumberBox
      id="{id}-x"
      value={roundMm(controls.size.x)}
      min={0.01}
      {max}
      step={0.01}
      onchange={(mm: number) => controls.setSize('x', mm)}
    />
    <span aria-hidden="true">×</span>
    <Label for="{id}-y" class="font-normal">Y</Label>
    <NumberBox
      id="{id}-y"
      value={roundMm(controls.size.y)}
      min={0.01}
      {max}
      step={0.01}
      onchange={(mm: number) => controls.setSize('y', mm)}
    />
    <span class="text-xs text-muted-foreground">mm</span>
  </div>
  <p class="text-xs text-muted-foreground">
    The aspect ratio is fixed by the art. The longest side is {range} mm.
  </p>
</fieldset>
