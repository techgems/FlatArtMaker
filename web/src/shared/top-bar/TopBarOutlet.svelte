<script lang="ts">
  import { setContext } from 'svelte';
  import type { TopBarContent } from './top-bar-slot.svelte';

  interface Props {
    /** Render inside `{#key}` on it: the contexts are set once, when this mounts. */
    content: TopBarContent;
  }

  let { content }: Props = $props();

  // Give the page's snippet the page's contexts back. Contexts can only be set
  // while mounting, so new content needs a new outlet: hence the `{#key}`.
  // svelte-ignore state_referenced_locally
  for (const [key, value] of content.contexts) setContext(key, value);
</script>

{@render content.snippet()}
