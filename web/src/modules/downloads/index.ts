// Public surface of the downloads module. Other modules import only from here.
export { default as DownloadBar } from './components/DownloadBar.svelte';
export {
  Downloads,
  type DownloadClient,
  type DownloadFormat,
  type DownloadOptions,
  type DownloadSource,
} from './downloads.svelte';
