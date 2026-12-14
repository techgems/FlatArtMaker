<script lang="ts">
  import { tick } from 'svelte';
  import { Input } from '$shared/ui/input/index.js';

  interface Props {
    id: string;
    value: number;
    min: number;
    /** Leave out for no upper limit. */
    max?: number;
    step: number;
    disabled?: boolean;
    label?: string;
    /** Receives what was typed; the parent decides what to keep. */
    onchange: (value: number) => void;
  }

  let { id, value, min, max, step, disabled = false, label, onchange }: Props = $props();

  async function commit(input: HTMLInputElement): Promise<void> {
    onchange(input.valueAsNumber);
    // A clamped or rejected entry leaves `value` as it was, which wouldn't
    // redraw the box: show the value in use.
    await tick();
    input.value = String(value);
  }
</script>

<Input
  {id}
  type="number"
  class="h-8 w-18 px-2 tabular-nums"
  {min}
  {max}
  {step}
  {value}
  {disabled}
  aria-label={label}
  onchange={(event: Event & { currentTarget: HTMLInputElement }) =>
    void commit(event.currentTarget)}
/>
