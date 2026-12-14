// Public surface of the controls module. Other modules import only from here.
export { default as ControlsPanel } from './components/ControlsPanel.svelte';
export { default as NumberField } from './components/NumberField.svelte';
export { default as SizeControl } from './components/SizeControl.svelte';
export { fit } from './utils/clamp';
export { LIMITS, type Limit } from './utils/limits';
export {
  longestSide,
  printSize,
  scaleFor,
  type PrintSize,
  type SizeLimit,
  type SizeSide,
  type SizeSource,
} from './utils/size';
