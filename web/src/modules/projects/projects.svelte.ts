import {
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

export interface ProjectsOptions {
  /** How long work must stay unchanged before it's saved. */
  readonly delayMs?: number;
}

function message(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/**
 * Saved projects: the Recent list, the project being worked on, and its
 * autosave. Storage trouble becomes a notice; the work itself carries on.
 */
export class Projects {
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
  #pending: ProjectWork | null = null;

  constructor(store: ProjectStore, options: ProjectsOptions = {}) {
    this.#store = store;
    this.thumbnails = new Thumbnails(store);
    this.#delayMs = options.delayMs ?? 500;
    if (!store.available) this.notice = 'unavailable';
  }

  async refresh(): Promise<void> {
    if (!this.#store.available) return;
    await this.#attempt(async () => {
      this.recent = await this.#store.list();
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
  async create(name: string, image: Blob, work: ProjectWork): Promise<void> {
    this.#forget();
    if (!this.#store.available) return;
    await this.#attempt(async () => {
      const created = await this.#store.create({ name, image, ...work });
      this.currentId = created.id;
      await this.refresh();
    });
  }

  /**
   * A saved project to reopen, or `null` if it can't be read, or if flat
   * art no longer opens it: then `unsupported` names it, so the user is told.
   */
  async load(id: string): Promise<SavedProject | null> {
    this.#forget();
    this.unsupported = null;
    let project: SavedProject | null = null;
    await this.#attempt(async () => {
      const loaded = await this.#store.load(id);
      if (isSupportedOriginal(loaded.image.type)) project = loaded;
      else this.unsupported = id;
    });
    return project;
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
  changed(work: ProjectWork): void {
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
