<script lang="ts">
  import type { Snippet } from 'svelte';
  import { reveal } from '../utils/reveal';

  interface Props {
    /** Names the section's heading, `<id>-heading`, which labels it. */
    id: string;
    title: string;
    children: Snippet;
  }

  let { id, title, children }: Props = $props();
</script>

<!-- Rises 32px and fades in the first time it scrolls into view (skill B7);
     under reduced motion it only fades. -->
<section
  aria-labelledby="{id}-heading"
  {@attach reveal}
  class="mx-auto flex w-full max-w-5xl flex-col gap-8 px-6 py-16 transition-[opacity,translate] duration-700 ease-weighted data-[reveal=pending]:translate-y-8 data-[reveal=pending]:opacity-0 motion-reduce:data-[reveal=pending]:translate-y-0 md:py-24"
>
  <!-- scroll-mt clears the shell's header when a link scrolls here. -->
  <h2 id="{id}-heading" class="m-0 scroll-mt-24 heading-4 text-balance outline-none md:heading-3">
    {title}
  </h2>
  {@render children()}
</section>
