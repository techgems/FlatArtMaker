// Public surface of the acrylic session module. Other modules import only from here.
export {
  AcrylicSession,
  type AcrylicPhase,
  type AcrylicProgress,
  type AcrylicSessionOptions,
  type AcrylicWork,
  type LabelMapShape,
} from './acrylic-session.svelte';
export { getAcrylicSession, setAcrylicSession } from './context';
export { ACRYLIC_DEFAULTS } from './utils/defaults';
