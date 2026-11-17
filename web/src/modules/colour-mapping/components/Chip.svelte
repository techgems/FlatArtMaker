<script lang="ts">
  import { textOn } from '../../colours';
  import type { Rgb } from '../../engine';
  import { css } from '../utils/colour';

  interface Props {
    display: Rgb;
    /** The filament slot; `null` for an empty colour, which shows a warning mark. */
    slot: number | null;
    small?: boolean;
  }

  let { display, slot, small = false }: Props = $props();
</script>

<span
  class={['chip', small && 'small']}
  style:background={css(display)}
  style:color={textOn(display)}
  aria-hidden="true">{slot ?? '!'}</span
>

<style>
  .chip {
    display: inline-grid;
    flex: none;
    place-items: center;
    width: 2rem;
    height: 2rem;
    font-size: 0.9rem;
    font-weight: 700;
    border: 1px solid var(--color-border);
    border-radius: 50%;
  }

  .small {
    width: 1.5rem;
    height: 1.5rem;
    font-size: 0.75rem;
  }
</style>
