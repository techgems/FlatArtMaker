<script lang="ts">
  import type { ComponentProps, Snippet } from 'svelte';
  import { Button, type ButtonSize, type ButtonVariant } from '$shared/ui/button/index.js';
  import * as Tooltip from '$shared/ui/tooltip/index.js';

  type TriggerProps = Omit<
    ComponentProps<typeof Tooltip.Trigger>,
    'aria-label' | 'child' | 'children'
  >;

  type Props = TriggerProps & {
    /** The button's name: its `aria-label` and its tooltip. */
    label: string;
    variant?: ButtonVariant;
    size?: ButtonSize;
    children: Snippet;
  };

  // `rest` may carry another trigger's props (a popover's), which the tooltip trigger merges.
  let { label, variant = 'ghost', size = 'icon-sm', children, ...rest }: Props = $props();
</script>

<Tooltip.Root>
  <Tooltip.Trigger {...rest} aria-label={label}>
    {#snippet child({ props })}
      <Button {...props} {variant} {size}>{@render children()}</Button>
    {/snippet}
  </Tooltip.Trigger>
  <Tooltip.Content>{label}</Tooltip.Content>
</Tooltip.Root>
