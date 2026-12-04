<script lang="ts">
  import { getAllContexts, type Snippet } from 'svelte';
  import { getTopBarSlot, type TopBarContent } from './top-bar-slot.svelte';

  interface Props {
    /** Shown in the shell's top bar for as long as this component is mounted. */
    children: Snippet;
  }

  let { children }: Props = $props();

  const slot = getTopBarSlot();
  const contexts = getAllContexts();

  // The top bar sits outside the page, so the page hands it this snippet,
  // with its contexts for the components inside.
  $effect(() => {
    const content: TopBarContent = { snippet: children, contexts };
    slot.content = content;
    return () => {
      if (slot.content === content) slot.content = null;
    };
  });
</script>
