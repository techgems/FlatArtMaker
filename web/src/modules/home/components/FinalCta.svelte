<script lang="ts">
  import { reveal } from '../utils/reveal';
  import PrimaryAction from './PrimaryAction.svelte';
</script>

<!-- The hero's call to action again, the same words and link. -->
<section
  aria-label="Get started"
  {@attach reveal}
  class="mx-auto w-full max-w-5xl px-6 pt-8 pb-24 transition-[opacity,translate] duration-700 ease-weighted data-[reveal=pending]:translate-y-8 data-[reveal=pending]:opacity-0 motion-reduce:data-[reveal=pending]:translate-y-0"
>
  <div class="rounded-2xl border bg-card px-6 py-12">
    <PrimaryAction />
  </div>
</section>
