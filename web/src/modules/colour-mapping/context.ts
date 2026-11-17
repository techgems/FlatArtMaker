import { createContext } from 'svelte';
import type { ColourEditor } from './editor.svelte';

export const [getColourEditor, setColourEditor] = createContext<ColourEditor>();
