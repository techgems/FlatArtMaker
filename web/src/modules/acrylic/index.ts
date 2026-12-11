// Public surface of the acrylic flat-to-paint applet. The applet registry
// loads it lazily, so its modules (and its engine) load only when it opens.
export { default as AcrylicPage } from './components/AcrylicPage.svelte';
