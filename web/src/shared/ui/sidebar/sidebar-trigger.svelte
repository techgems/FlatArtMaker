<script lang="ts">
  import PanelLeftIcon from '@lucide/svelte/icons/panel-left';
  import { Button, type ButtonProps } from '$shared/ui/button/index.js';
  import { cn } from '$shared/ui/utils.js';
  import { useSidebar } from './context.svelte.js';

  let {
    ref = $bindable(null),
    class: className,
    onclick,
    ...restProps
  }: Omit<ButtonProps, 'onclick'> & { onclick?: (e: MouseEvent) => void } = $props();

  const sidebar = useSidebar();
</script>

<Button
  bind:ref
  data-sidebar="trigger"
  data-slot="sidebar-trigger"
  variant="ghost"
  size="icon-sm"
  class={cn(className)}
  type="button"
  onclick={(e: MouseEvent) => {
    onclick?.(e);
    sidebar.toggle();
  }}
  {...restProps}
>
  <PanelLeftIcon class="cn-rtl-flip" />
  <span class="sr-only">Toggle sidebar</span>
</Button>
