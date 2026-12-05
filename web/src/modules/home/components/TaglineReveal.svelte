<script lang="ts">
  import { TAGLINE } from '../content';
  import { revealWords } from '../utils/reveal';

  // Each word keeps the space after it, so the spans sit side by side and
  // the lines still wrap between words.
  const lines = TAGLINE.map((line) =>
    line.split(' ').map((word, index, all) => (index < all.length - 1 ? `${word} ` : word)),
  );
</script>

<!-- Skill B11: each word goes from muted to full colour as it scrolls past a
     line 60% down the screen. Under reduced motion it shows at full colour. -->
<section aria-label="In short" class="mx-auto w-full max-w-5xl px-6 py-24">
  <p {@attach revealWords} class="m-0 max-w-[680px] heading-3 text-balance lg:heading-2">
    {#each lines as words, lineIndex (lineIndex)}
      {#if lineIndex > 0}<br />{/if}
      {#each words as word, wordIndex (wordIndex)}
        <span
          data-word
          class="opacity-30 transition-opacity duration-500 ease-weighted data-[word=on]:opacity-100 motion-reduce:opacity-100"
          >{word}</span
        >
      {/each}
    {/each}
  </p>
</section>
