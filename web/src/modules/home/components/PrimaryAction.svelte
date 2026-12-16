<script lang="ts">
  import ArrowDownIcon from '@lucide/svelte/icons/arrow-down';
  import { MAKE_SECTION_ID, PRIMARY_ACTION } from '../content';
  import { PRIMARY_BUTTON } from '../utils/button';
  import ProofLine from './ProofLine.svelte';

  const headingId = `${MAKE_SECTION_ID}-heading`;

  /** Scrolls to "What can you make?" and moves focus to its heading, so the
      next Tab lands on the first card. Instant under reduced motion. */
  function goToChoices(event: MouseEvent): void {
    const heading = document.getElementById(headingId);
    if (heading === null) return;
    event.preventDefault();
    const reduce = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    heading.scrollIntoView({ behavior: reduce ? 'instant' : 'smooth', block: 'start' });
    // Focusable from script only: the heading stays out of the Tab order.
    heading.tabIndex = -1;
    heading.focus({ preventScroll: true });
  }
</script>

<!-- The page's one call to action, with the risk reversal beside it. -->
<div class="flex flex-col items-center gap-4">
  <a href="#{headingId}" onclick={goToChoices} class={PRIMARY_BUTTON}>
    {PRIMARY_ACTION.label}
    <ArrowDownIcon aria-hidden="true" class="size-4" />
  </a>
  <ProofLine />
</div>
