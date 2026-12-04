import { createContext, type Snippet } from 'svelte';

/** What a page puts in the top bar, with the contexts it was written in. */
export interface TopBarContent {
  readonly snippet: Snippet;
  /**
   * The page's contexts. A snippet rendered in the top bar would otherwise
   * see the shell's contexts, not the page's.
   */
  readonly contexts: ReadonlyMap<unknown, unknown>;
}

/**
 * The part of the app shell's top bar that the open page fills, through
 * `TopBarActions`; `TopBarOutlet` shows it. Empty when the page puts nothing there.
 */
export class TopBarSlot {
  content = $state.raw<TopBarContent | null>(null);
}

export const [getTopBarSlot, setTopBarSlot] = createContext<TopBarSlot>();
