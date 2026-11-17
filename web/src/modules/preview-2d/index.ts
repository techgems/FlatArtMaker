// Public surface of the 2D preview module. Other modules import only from here.
export { default as PreviewPanel } from './components/PreviewPanel.svelte';
export { paintLabels } from './utils/paint-labels';
export { PreviewTabs, type PreviewTab } from './preview-tabs.svelte';
export { getPreviewTabs, setPreviewTabs } from './context';
