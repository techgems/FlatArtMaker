import { createContext } from 'svelte';
import type { AppRouter } from './app-router.svelte';

export const [getAppRouter, setAppRouter] = createContext<AppRouter>();
