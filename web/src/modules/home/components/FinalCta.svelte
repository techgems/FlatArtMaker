<script lang="ts">
  import ArrowRightIcon from '@lucide/svelte/icons/arrow-right';
  import { readyApplets } from '../../applets';
  import { FINAL_CTA, MAKE } from '../content';
  import { PRIMARY_BUTTON } from '../utils/button';
  import { reveal } from '../utils/reveal';
  import ProofLine from './ProofLine.svelte';

  const applets = readyApplets();
</script>

<!-- One button per applet: scrolling back up from the page's end would be a
     poor last step (task 48, "Visual decisions that override the skill"). -->
<section
  aria-labelledby="final-heading"
  {@attach reveal}
  class="mx-auto w-full max-w-5xl px-6 pt-8 pb-16 transition-[opacity,translate] duration-700 ease-weighted data-[reveal=pending]:translate-y-8 data-[reveal=pending]:opacity-0 motion-reduce:data-[reveal=pending]:translate-y-0"
>
  <div class="flex flex-col items-center gap-6 rounded-2xl border bg-card px-6 py-12 text-center">
    <h2 id="final-heading" class="m-0 heading-4 text-balance md:heading-3">{FINAL_CTA.heading}</h2>
    <ul class="m-0 flex list-none flex-wrap justify-center gap-4 p-0">
      {#each applets as applet (applet.id)}
        <li>
          <a href={applet.path} class={PRIMARY_BUTTON}>
            {MAKE.action}
            {applet.name}
            <ArrowRightIcon aria-hidden="true" class="size-4" />
          </a>
        </li>
      {/each}
    </ul>
    <ProofLine />
  </div>
</section>
