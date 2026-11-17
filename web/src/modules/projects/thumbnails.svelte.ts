import type { ProjectStore, ProjectSummary } from './project-store';

/**
 * Each listed project's image, as an object URL for its card. URLs are
 * made once per project and freed when it leaves the list.
 */
export class Thumbnails {
  /** Object URLs by project ID. */
  urls = $state.raw<Readonly<Record<string, string>>>({});

  readonly #store: Pick<ProjectStore, 'image'>;

  constructor(store: Pick<ProjectStore, 'image'>) {
    this.#store = store;
  }

  /** Loads the images of projects new to the list and frees those gone from it. */
  async sync(projects: readonly ProjectSummary[]): Promise<void> {
    const listed = projects.map((p) => p.id);
    const kept: Record<string, string> = {};
    for (const [id, url] of Object.entries(this.urls)) {
      if (listed.includes(id)) kept[id] = url;
      else URL.revokeObjectURL(url);
    }
    const loaded = await Promise.all(
      listed
        .filter((id) => !(id in kept))
        .map(async (id) => {
          try {
            return [id, URL.createObjectURL(await this.#store.image(id))] as const;
          } catch {
            // No image: the card shows the project's name instead.
            return null;
          }
        }),
    );
    for (const entry of loaded) if (entry) kept[entry[0]] = entry[1];
    this.urls = kept;
  }

  dispose(): void {
    for (const url of Object.values(this.urls)) URL.revokeObjectURL(url);
    this.urls = {};
  }
}
