import type { Attachment } from 'svelte/attachments';

/** Gap between words that light up together (skill B7, B11). */
const WORD_STEP_MS = 60;

function reducedMotion(): boolean {
  return window.matchMedia('(prefers-reduced-motion: reduce)').matches;
}

/**
 * Marks a section `data-reveal="pending"` until it first enters view, then
 * `"shown"`, once (skill B7). The styles do the moving; without JavaScript
 * the attribute is never set, so the section simply shows.
 */
export const reveal: Attachment<HTMLElement> = (node) => {
  if (typeof IntersectionObserver === 'undefined') return;
  node.dataset.reveal = 'pending';
  const observer = new IntersectionObserver(
    (entries) => {
      if (!entries.some((entry) => entry.isIntersecting)) return;
      node.dataset.reveal = 'shown';
      observer.disconnect();
    },
    { rootMargin: '0px 0px -10% 0px' },
  );
  observer.observe(node);
  return () => observer.disconnect();
};

/**
 * Lights up the `[data-word]` elements inside, in reading order, as they
 * cross a line 60% down the viewport (skill B11). When a word crosses, every
 * word before it lights too, one after another: a fast scroll can carry
 * words past the line between frames without them ever reporting it. With
 * reduced motion they all light at once.
 */
export const revealWords: Attachment<HTMLElement> = (node) => {
  const words = [...node.querySelectorAll<HTMLElement>('[data-word]')];
  let lit = 0;
  const lightUpTo = (end: number): void => {
    for (let index = lit; index < end; index++) {
      const word = words[index];
      if (!word) continue;
      word.style.transitionDelay = `${(index - lit) * WORD_STEP_MS}ms`;
      word.dataset.word = 'on';
    }
    lit = Math.max(lit, end);
  };
  if (typeof IntersectionObserver === 'undefined' || reducedMotion()) {
    for (const word of words) word.dataset.word = 'on';
    return;
  }
  const observer = new IntersectionObserver(
    (entries) => {
      let last = -1;
      for (const entry of entries) {
        // In the zone above the line, or already scrolled out above it.
        const passed = entry.isIntersecting || entry.boundingClientRect.top < 0;
        if (passed) last = Math.max(last, words.indexOf(entry.target as HTMLElement));
      }
      if (last >= lit) lightUpTo(last + 1);
      if (lit === words.length) observer.disconnect();
    },
    { rootMargin: '0px 0px -40% 0px', threshold: 1 },
  );
  for (const word of words) observer.observe(word);
  return () => observer.disconnect();
};
