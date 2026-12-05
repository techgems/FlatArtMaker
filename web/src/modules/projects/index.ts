// Public surface of the projects module. Other modules import only from here.
export type {
  NewProject,
  ProjectStore,
  ProjectSummary,
  ProjectWork,
  SavedProject,
} from './project-store';
export { ProjectNotFoundError, StorageFullError, StorageUnavailableError } from './project-store';
export { createBrowserProjectStore, createMemoryProjectStore } from './local-project-store';
export { Projects, type LoadResult } from './projects.svelte';
export { getProjects, setProjects, getProjectStore, setProjectStore } from './context';
export { updatedAt } from './utils/updated-at';
export { default as ProjectGrid } from './components/ProjectGrid.svelte';
export { default as StorageNotice } from './components/StorageNotice.svelte';
