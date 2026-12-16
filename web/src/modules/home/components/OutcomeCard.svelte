<script lang="ts">
  import ArrowRightIcon from '@lucide/svelte/icons/arrow-right';
  import type { ReadyApplet } from '../../applets';
  import { MAKE, type MakeCard } from '../content';
  import { PRIMARY_BUTTON } from '../utils/button';

  interface Props {
    card: MakeCard;
    /** The registry's entry for `card.appletId`: its name and path. */
    applet: ReadyApplet;
  }

  let { card, applet }: Props = $props();

  // The picture fills the card's left half from 768px (at most 488px in the
  // 1024px column), and the card's width on a phone. The SVG inset is a
  // quarter or a third of that.
  const AFTER_SIZES = '(min-width: 1024px) 488px, (min-width: 768px) 50vw, calc(100vw - 48px)';
  const BEFORE_SIZES = '(min-width: 1024px) 122px, (min-width: 768px) 12vw, 30vw';
  // 12px from the card's 16px corner: 16 − 12 = 4px (skill B3).
  const label = 'rounded-sm bg-background/80 px-2 py-1 backdrop-blur-sm';
</script>

<article class="grid overflow-hidden rounded-2xl border bg-card md:grid-cols-2">
  <div class="relative flex items-center bg-background">
    <img
      src={card.after.src}
      srcset={card.after.srcset}
      sizes={AFTER_SIZES}
      alt={card.after.alt}
      width={card.after.width}
      height={card.after.height}
      loading="lazy"
      decoding="async"
      class="block h-auto w-full"
    />
    <p class={['absolute top-3 left-3 m-0 caption-3 tracking-wide uppercase', label]}>
      {applet.name} · {card.outputs}
    </p>
    <p class={['absolute right-3 bottom-3 m-0 caption-4 text-muted-foreground', label]}>
      {MAKE.afterLabel}
    </p>
    <figure class="absolute bottom-3 left-3 m-0 flex w-1/3 flex-col gap-1 sm:w-1/4">
      <div class="rounded-sm border bg-card p-2">
        <img
          src={card.before.src}
          srcset={card.before.srcset}
          sizes={BEFORE_SIZES}
          alt={card.before.alt}
          width={card.before.width}
          height={card.before.height}
          loading="lazy"
          decoding="async"
          class="block h-auto w-full"
        />
      </div>
      <figcaption class={['self-start caption-4 text-muted-foreground', label]}>
        {MAKE.beforeLabel}
      </figcaption>
    </figure>
  </div>

  <div class="flex flex-col gap-4 p-6 md:p-8">
    {#if card.badge}
      <span class="self-start rounded-full bg-secondary/15 px-2 py-0.5 caption-3 text-secondary">
        {card.badge}
      </span>
    {/if}
    <h3 class="m-0 heading-5 text-balance">{card.title}</h3>
    <p class="m-0 body-3 text-pretty text-muted-foreground">{card.description}</p>
    <ul class="m-0 flex list-none flex-wrap gap-2 p-0">
      {#each card.chips as chip (chip)}
        <li class="rounded-full border px-3 py-1 caption-4">{chip}</li>
      {/each}
    </ul>
    <a href={applet.path} class={[PRIMARY_BUTTON, 'mt-auto w-full']}>
      {MAKE.action}
      {applet.name}
      <ArrowRightIcon aria-hidden="true" class="size-4" />
    </a>
  </div>
</article>
