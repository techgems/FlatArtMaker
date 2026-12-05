import type { ProjectStore } from '../projects';
import { latestProjects, type LatestProject, type NamedApplet } from './utils/latest-projects';

export type RecentWorkStatus = 'loading' | 'ready' | 'unavailable';

/** The home page's "continue where you left off" row: each applet's latest project. */
export class RecentWork {
  status = $state<RecentWorkStatus>('loading');
  items = $state.raw<LatestProject[]>([]);

  readonly #store: ProjectStore;
  readonly #applets: readonly NamedApplet[];

  constructor(store: ProjectStore, applets: readonly NamedApplet[]) {
    this.#store = store;
    this.#applets = applets;
  }

  /** Reads the project list. A storage failure only hides the row. */
  async load(): Promise<void> {
    if (!this.#store.available) {
      this.status = 'unavailable';
      return;
    }
    try {
      this.items = latestProjects(await this.#store.list(), this.#applets);
      this.status = 'ready';
    } catch {
      this.status = 'unavailable';
    }
  }
}
