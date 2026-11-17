// Public surface of the colours module. Other modules import only from here.
export { default as ColourSummary } from './components/ColourSummary.svelte';
export { coverage, type ColourCoverage } from './utils/coverage';
export { textOn } from './utils/contrast';
