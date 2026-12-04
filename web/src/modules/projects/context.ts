import { createContext } from 'svelte';
import type { ProjectStore } from './project-store';
import type { Projects } from './projects.svelte';

/** One applet's projects, set by its page. */
export const [getProjects, setProjects] = createContext<Projects>();
/** Where every applet's projects are kept, set once by the wiring. */
export const [getProjectStore, setProjectStore] = createContext<ProjectStore>();
