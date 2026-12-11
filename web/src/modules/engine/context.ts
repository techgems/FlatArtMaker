import { createContext } from 'svelte';
import type { AcrylicEngineClient } from './acrylic-engine-client';
import type { EngineClient } from './engine-client';
import type { EngineStatus } from './engine-status.svelte';

export const [getEngineClient, setEngineClient] = createContext<EngineClient>();
export const [getEngineStatus, setEngineStatus] = createContext<EngineStatus>();
export const [getAcrylicEngineClient, setAcrylicEngineClient] =
  createContext<AcrylicEngineClient>();
