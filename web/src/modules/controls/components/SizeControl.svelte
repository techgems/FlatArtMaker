<script lang="ts">
  import { Label } from '$shared/ui/label/index.js';
  import { Slider } from '$shared/ui/slider/index.js';
  import type { Controls } from '../controls.svelte';
  import { LIMITS } from '../utils/limits';
  import { roundMm } from '../utils/size';
  import NumberBox from './NumberBox.svelte';

  let { controls }: { controls: Controls } = $props();

  const id = $props.id();
  const { min, max } = LIMITS.longestSide;
</script>

<fieldset class="grid gap-2">
  <legend class="mb-1 text-sm font-medium">Size</legend>
  <Slider
    type="single"
    thumbLabel="Size (longest side)"
    {min}
    {max}
    step={LIMITS.longestSide.step}
    value={controls.longestSide}
    onValueChange={(mm: number) => controls.setSize('longest', mm)}
  />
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
    The aspect ratio is fixed by the art. The longest side is {min}–{max} mm.
  </p>
</fieldset>
