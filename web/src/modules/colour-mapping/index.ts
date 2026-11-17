// Public surface of the colour-mapping module. Other modules import only from here.
export { ColourEditor, type EditorSource } from './editor.svelte';
export { getColourEditor, setColourEditor } from './context';
export { default as ColourEditorDialog } from './components/ColourEditorDialog.svelte';
