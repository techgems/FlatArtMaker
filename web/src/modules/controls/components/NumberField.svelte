<script lang="ts">
  import { Label } from '$shared/ui/label/index.js';
  import { Slider } from '$shared/ui/slider/index.js';
  import type { Limit } from '../utils/limits';
  import NumberBox from './NumberBox.svelte';

  interface Props {
    label: string;
    value: number;
    limit: Limit;
    unit?: string;
    disabled?: boolean;
    /** Says why the field is disabled, or what a special value means. */
    hint?: string;
    onchange: (value: number) => void;
  }

  let { label, value, limit, unit = '', disabled = false, hint, onchange }: Props = $props();

  const id = $props.id();
</script>

<div class="grid gap-1.5">
  <Label for="{id}-box" class="font-normal">{label}</Label>
  <div class="flex items-center gap-2">
    <div class="min-w-0 flex-1">
      <Slider
        type="single"
        thumbLabel={label}
        min={limit.min}
        max={limit.max}
        step={limit.step}
        {value}
        {disabled}
        onValueChange={onchange}
      />
    </div>
    <NumberBox
      id="{id}-box"
      {value}
      min={limit.min}
      max={limit.max}
      step={limit.step}
      {disabled}
      {onchange}
    />
    <span class="w-8 text-sm text-muted-foreground">{unit}</span>
  </div>
  {#if hint}
    <p class="text-xs text-muted-foreground">{hint}</p>
  {/if}
</div>
