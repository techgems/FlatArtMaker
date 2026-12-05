<script lang="ts">
  import { PICTURES, PROOF } from '../content';
  import Section from './Section.svelte';

  // Two columns from 640px, each under 480px; one column on a phone. The
  // SVG sits inside 24px padding on each side.
  const figures = [
    {
      picture: PICTURES.svg,
      caption: PROOF.before,
      surface: 'bg-card p-6',
      sizes: '(min-width: 640px) 430px, calc(100vw - 96px)',
    },
    {
      picture: PICTURES.model,
      caption: PROOF.after,
      surface: 'bg-background',
      sizes: '(min-width: 640px) 480px, calc(100vw - 48px)',
    },
  ];
</script>

<Section id="proof" title="From SVG to model">
  <div class="grid gap-6 sm:grid-cols-2">
    {#each figures as { picture, caption, surface, sizes } (picture.src)}
      <figure class="m-0 flex flex-col gap-3">
        <div
          class={[
            'flex aspect-square items-center justify-center overflow-hidden rounded-xl border',
            surface,
          ]}
        >
          <img
            src={picture.src}
            srcset={picture.srcset}
            {sizes}
            alt={picture.alt}
            width={picture.width}
            height={picture.height}
            loading="lazy"
            decoding="async"
            class="h-auto max-h-full w-full object-contain"
          />
        </div>
        <figcaption class="caption-2 text-pretty text-muted-foreground">{caption}</figcaption>
      </figure>
    {/each}
  </div>
</Section>
