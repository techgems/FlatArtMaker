import { createContext } from 'svelte';
import type { AcrylicSession } from './acrylic-session.svelte';

export const [getAcrylicSession, setAcrylicSession] = createContext<AcrylicSession>();
