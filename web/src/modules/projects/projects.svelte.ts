import {
  ProjectNotFoundError,
  StorageFullError,
  StorageUnavailableError,
  type ProjectStore,
  type ProjectSummary,
  type ProjectWork,
  type SavedProject,
} from './project-store';
import { Thumbnails } from './thumbnails.svelte';
import { isSupportedOriginal } from './utils/original';

/** Why projects aren't being kept, if they aren't. */
export type StorageNotice = 'full' | 'unavailable' | null;

/** What opening a saved project came to. */
export type LoadResult<W extends ProjectWork = ProjectWork> =
  | { readonly kind: 'opened'; readonly project: SavedProject<W> }
  /** It belongs to another applet, which opens it instead. */
  | { readonly kind: 'elsewhere'; readonly applet: string }
  /** Nothing is stored under that id: it was deleted, or never existed. */
  | { readonly kind: 'missing' }
  /** It can't be opened here; `unsupported` or `error` says why. */
  | { readonly kind: 'failed' };

export interface ProjectsOptions {
  /** How long work must stay unchanged before it's saved. */
  readonly delayMs?: number;
}

function message(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/**
 * One applet's saved projects: its Recent list, the project being worked
 * on, and its autosave. Storage trouble becomes a notice; the work itself
 * carries on. `W` is the applet's work, as its session gives it.
 */
export class Projects<W extends ProjectWork = ProjectWork> {
  /** The applet whose projects these are. */
  readonly applet: string;
  recent = $state.raw<readonly ProjectSummary[]>([]);
  /** The open project, which changes are saved to. */
  currentId = $state<string | null>(null);
  notice = $state<StorageNotice>(null);
  error = $state<string | null>(null);
  /** The "Delete old projects" dialog is open. */
  managing = $state(false);
  /** The project the user tried to open that flat art no longer opens, while that's shown. */
  unsupported = $state<string | null>(null);
  /** Each listed project's original file, for its card. */
  readonly thumbnails: Thumbnails;

  readonly #store: ProjectStore;
  readonly #delayMs: number;
  #timer: ReturnType<typeof setTimeout> | undefined;
  /** The latest work not yet saved. */
  #pending: W | null = null;

  constructor(store: ProjectStore, applet: string, options: ProjectsOptions = {}) {
    this.#store = store;
    this.applet = applet;
    this.thumbnails = new Thumbnails(store);
    this.#delayMs = options.delayMs ?? 500;
    if (!store.available) this.notice = 'unavailable';
  }

  async refresh(): Promise<void> {
    if (!this.#store.available) return;
    await this.#attempt(async () => {
      const all = await this.#store.list();
      this.recent = all.filter((project) => project.applet === this.applet);
      await this.thumbnails.sync(this.recent);
    });
  }

  /**
   * Whether flat art still opens project `id` (SPEC "Saved projects"): not
   * one made from an image. True until its file has been looked at.
   */
  isSupported(id: string): boolean {
    const type = this.thumbnails.types[id];
    return type === undefined || isSupportedOriginal(type);
  }

  /** Starts a project for a newly opened SVG, named after its file. */
  async create(name: string, image: Blob, work: W): Promise<void> {
    this.#forget();
    if (!this.#store.available) return;
    await this.#attempt(async () => {
      const created = await this.#store.create({ applet: this.applet, name, image, ...work });
      this.currentId = created.id;
      await this.refresh();
    });
  }

  /**
   * Reads a saved project to reopen. If flat art no longer opens it,
   * `unsupported` names it, so the user is told.
   */
  async load(id: string): Promise<LoadResult<W>> {
    this.#forget();
    this.unsupported = null;
    let result: LoadResult<W> = { kind: 'failed' };
    await this.#attempt(async () => {
      try {
        const loaded = await this.#store.load(id);
        if (loaded.applet !== this.applet) result = { kind: 'elsewhere', applet: loaded.applet };
        else if (isSupportedOriginal(loaded.image.type))
          // This applet saved it, so its work is this applet's `W`; the
          // engine checks the settings when the project opens.
          result = { kind: 'opened', project: loaded as SavedProject<W> };
        else this.unsupported = id;
      } catch (cause) {
        // A missing project is an answer, not a storage failure.
        if (!(cause instanceof ProjectNotFoundError)) throw cause;
        result = { kind: 'missing' };
      }
    });
    return result;
  }

  /** Hides the note that a project no longer opens. */
  dismissUnsupported(): void {
    this.unsupported = null;
  }

  /** Makes `id` the open project, once its work is back on screen. */
  resume(id: string): void {
    this.currentId = id;
  }

  /** The work changed: save it once it settles. */
  changed(work: W): void {
    if (this.currentId === null || !this.#store.available) return;
    this.#pending = work;
    clearTimeout(this.#timer);
    this.#timer = setTimeout(() => void this.flush(), this.#delayMs);
  }

  /** Saves pending work now. */
  async flush(): Promise<void> {
    clearTimeout(this.#timer);
    const [id, work] = [this.currentId, this.#pending];
    if (id === null || work === null) return;
    const saved = await this.#attempt(() => this.#store.save(id, work));
    if (saved) {
      if (this.#pending === work) this.#pending = null;
      if (this.notice === 'full') this.notice = null;
      await this.refresh();
    }
  }

  /** Saves what's pending and stops saving: the project was closed. */
  async close(): Promise<void> {
    await this.flush();
    this.#forget();
    await this.refresh();
  }

  async rename(id: string, name: string): Promise<void> {
    const trimmed = name.trim();
    if (trimmed === '') return;
    await this.#attempt(() => this.#store.rename(id, trimmed));
    await this.refresh();
  }

  /** Deletes a project. Space freed while storage was full retries the save. */
  async remove(id: string): Promise<void> {
    if (id === this.currentId) this.#forget();
    if (id === this.unsupported) this.unsupported = null;
    const removed = await this.#attempt(() => this.#store.remove(id));
    await this.refresh();
    if (removed && this.notice === 'full') await this.flush();
  }

  #forget(): void {
    clearTimeout(this.#timer);
    this.#pending = null;
    this.currentId = null;
  }

  /** Runs `work`, turning storage errors into notices. True if it succeeded. */
  async #attempt(work: () => Promise<void>): Promise<boolean> {
    try {
      await work();
      this.error = null;
      return true;
    } catch (cause) {
      if (cause instanceof StorageFullError) this.notice = 'full';
      else if (cause instanceof StorageUnavailableError) this.notice = 'unavailable';
      else this.error = message(cause);
      return false;
    }
  }
}
