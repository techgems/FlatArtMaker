<script lang="ts">
  import { textOn } from '../../colours';
  import type { Rgb } from '../../engine';
  import { css } from '../utils/colour';

  interface Props {
    display: Rgb;
    /** The filament slot (not `slot`, which Svelte reserves inside a component's children); `null` for an empty colour, which shows a warning mark. */
    slotNumber: number | null;
    small?: boolean;
  }

  let { display, slotNumber, small = false }: Props = $props();
</script>

<!-- The fill and text colours are data (the output colour), never theme colours. -->
<span
  class={[
    'inline-grid flex-none place-items-center rounded-full border border-border font-bold',
    small ? 'size-6 text-xs' : 'size-8 text-sm',
  ]}
  style:background={css(display)}
  style:color={textOn(display)}
  aria-hidden="true">{slotNumber ?? '!'}</span
>
