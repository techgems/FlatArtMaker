<script lang="ts">
  import { HERO, PICTURES } from '../content';
  import PrimaryAction from './PrimaryAction.svelte';

  const picture = PICTURES.model;
  /** Up to 768px wide (max-w-3xl); on a phone, the screen less the side padding.
      index.html preloads the same `srcset` with these `sizes`: keep them equal. */
  const HERO_SIZES = '(min-width: 864px) 768px, calc(100vw - 48px)';
</script>

<section
  aria-labelledby="hero-heading"
  class="mx-auto flex w-full max-w-5xl flex-col items-center gap-12 px-6 pt-16 pb-16 text-center md:pt-24"
>
  <div class="flex max-w-[680px] flex-col items-center gap-6">
    <!-- Heading 1 once the 680px column fits each half on one line (660px). -->
    <h1
      id="hero-heading"
      class="m-0 bg-linear-to-r from-[#ffffff] to-[#9b9b9b] bg-clip-text heading-4 text-balance text-transparent sm:heading-3 md:heading-2 lg:heading-1"
    >
      {HERO.headline[0]}<br class="hidden sm:inline" />
      {HERO.headline[1]}
    </h1>
    <p class="m-0 title-2 text-pretty text-muted-foreground">{HERO.subheadline}</p>
    <PrimaryAction />
  </div>
  <img
    src={picture.src}
    srcset={picture.srcset}
    sizes={HERO_SIZES}
    alt={picture.alt}
    width={picture.width}
    height={picture.height}
    fetchpriority="high"
    class="h-auto w-full max-w-3xl rounded-2xl border"
  />
</section>
