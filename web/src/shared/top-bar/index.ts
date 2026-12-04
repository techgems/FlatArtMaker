// The app shell's top-bar slot: each applet's page fills it with
// `TopBarActions`, and the shell shows it with `TopBarOutlet`.
export {
  TopBarSlot,
  getTopBarSlot,
  setTopBarSlot,
  type TopBarContent,
} from './top-bar-slot.svelte';
export { default as TopBarActions } from './TopBarActions.svelte';
export { default as TopBarOutlet } from './TopBarOutlet.svelte';
