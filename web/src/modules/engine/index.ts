// Public surface of the engine module. Other modules import only from here.
export type { EngineClient } from './engine-client';
export type { AcrylicEngineClient } from './acrylic-engine-client';
export type * from './types';
export { createWorkerEngineClient } from './worker-engine-client';
export { createLazyEngineClient } from './lazy-engine-client';
export { createFakeEngineClient } from './fake-engine-client';
export { createWorkerAcrylicEngineClient } from './worker-acrylic-engine-client';
export { createLazyAcrylicEngineClient } from './lazy-acrylic-engine-client';
export { createFakeAcrylicEngineClient } from './fake-acrylic-engine-client';
export { decodeImage } from './utils/decode-image';
export { EngineStatus, type EnginePhase } from './engine-status.svelte';
export {
  getEngineClient,
  setEngineClient,
  getEngineStatus,
  setEngineStatus,
  getAcrylicEngineClient,
  setAcrylicEngineClient,
} from './context';
export { default as EngineBadge } from './components/EngineBadge.svelte';
