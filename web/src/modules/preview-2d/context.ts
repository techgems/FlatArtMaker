import { createContext } from 'svelte';
import type { PreviewTabs } from './preview-tabs.svelte';

export const [getPreviewTabs, setPreviewTabs] = createContext<PreviewTabs>();
