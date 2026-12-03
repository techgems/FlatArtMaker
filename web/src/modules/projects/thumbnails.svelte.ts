import type { ProjectStore, ProjectSummary } from './project-store';

/**
 * Each listed project's original file, as an object URL for its card (and
 * for downloading it), with its MIME type. URLs are made once per project
 * and freed when it leaves the list.
 */
export class Thumbnails {
  /** Object URLs by project ID. */
  urls = $state.raw<Readonly<Record<string, string>>>({});
  /** MIME types by project ID, for the files in `urls`. */
  types = $state.raw<Readonly<Record<string, string>>>({});

  readonly #store: Pick<ProjectStore, 'image'>;

  constructor(store: Pick<ProjectStore, 'image'>) {
    this.#store = store;
  }

  /** Loads the files of projects new to the list and frees those gone from it. */
  async sync(projects: readonly ProjectSummary[]): Promise<void> {
    const listed = projects.map((p) => p.id);
    const kept: Record<string, string> = {};
    const types: Record<string, string> = {};
    for (const [id, url] of Object.entries(this.urls)) {
      if (listed.includes(id)) {
        kept[id] = url;
        types[id] = this.types[id] ?? '';
      } else URL.revokeObjectURL(url);
    }
    const loaded = await Promise.all(
      listed
        .filter((id) => !(id in kept))
        .map(async (id) => {
          try {
            const file = await this.#store.image(id);
            return { id, url: URL.createObjectURL(file), type: file.type };
          } catch {
            // No file: the card shows the project's name instead.
            return null;
          }
        }),
    );
    for (const entry of loaded) {
      if (entry === null) continue;
      kept[entry.id] = entry.url;
      types[entry.id] = entry.type;
    }
    this.urls = kept;
    this.types = types;
  }

  dispose(): void {
    for (const url of Object.values(this.urls)) URL.revokeObjectURL(url);
    this.urls = {};
    this.types = {};
  }
}
