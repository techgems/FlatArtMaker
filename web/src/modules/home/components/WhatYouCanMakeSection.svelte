<script lang="ts">
  import { findApplet, type ReadyApplet } from '../../applets';
  import { MAKE, MAKE_CARDS, MAKE_SECTION_ID, type MakeCard } from '../content';
  import OutcomeCard from './OutcomeCard.svelte';
  import Section from './Section.svelte';

  // Each card's name and path come from the registry. A card whose applet
  // isn't ready is dropped; home.test.ts keeps that from happening.
  const cards = MAKE_CARDS.flatMap((card): { card: MakeCard; applet: ReadyApplet }[] => {
    const applet = findApplet(card.appletId);
    return applet?.status === 'ready' ? [{ card, applet }] : [];
  });
</script>

<Section id={MAKE_SECTION_ID} title={MAKE.heading}>
  <p class="m-0 -mt-4 max-w-[680px] title-2 text-pretty text-muted-foreground">{MAKE.sentence}</p>
  <div class="flex flex-col gap-8">
    {#each cards as { card, applet } (card.title)}
      <OutcomeCard {card} {applet} />
    {/each}
  </div>
</Section>
