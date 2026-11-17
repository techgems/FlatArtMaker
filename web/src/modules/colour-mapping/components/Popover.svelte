<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    label: string;
    /** Called on a click outside it and its anchor, or on Esc. */
    onclose: () => void;
    children: Snippet;
  }

  let { label, onclose, children }: Props = $props();

  const GAP = 6;
  const MARGIN = 8;

  /**
   * Floats the popover by its parent element (the anchor), kept on screen,
   * and closes it on a press outside both. Fixed, so the side panel's
   * scrolling doesn't clip it.
   */
  function float(node: HTMLElement): () => void {
    const anchor = node.parentElement;
    if (anchor === null) return () => {};

    const place = (): void => {
      const at = anchor.getBoundingClientRect();
      const { width, height } = node.getBoundingClientRect();
      const below = at.bottom + GAP;
      const top = below + height <= innerHeight - MARGIN ? below : at.top - GAP - height;
      const left = Math.min(Math.max(at.left, MARGIN), innerWidth - width - MARGIN);
      node.style.top = `${Math.max(top, MARGIN)}px`;
      node.style.left = `${Math.max(left, MARGIN)}px`;
    };
    const onpointerdown = (event: PointerEvent): void => {
      const target = event.target;
      if (target instanceof Node && !node.contains(target) && !anchor.contains(target)) onclose();
    };

    place();
    const resized = new ResizeObserver(place);
    resized.observe(node);
    addEventListener('scroll', place, true);
    addEventListener('resize', place);
    document.addEventListener('pointerdown', onpointerdown, true);
    return () => {
      resized.disconnect();
      removeEventListener('scroll', place, true);
      removeEventListener('resize', place);
      document.removeEventListener('pointerdown', onpointerdown, true);
    };
  }

  /** Esc closes the popover, not the editor around it. */
  function escapeCloses(node: HTMLElement): () => void {
    const onkeydown = (event: KeyboardEvent): void => {
      if (event.key !== 'Escape') return;
      event.preventDefault();
      event.stopPropagation();
      onclose();
    };
    node.addEventListener('keydown', onkeydown);
    return () => node.removeEventListener('keydown', onkeydown);
  }
</script>

<div class="popover" role="dialog" aria-label={label} {@attach float} {@attach escapeCloses}>
  {@render children()}
</div>

<style>
  .popover {
    position: fixed;
    z-index: 10;
    width: max-content;
    max-width: min(18rem, calc(100vw - 16px));
    box-shadow: 0 6px 20px rgb(0 0 0 / 25%);
    border-radius: var(--radius);
  }
</style>
