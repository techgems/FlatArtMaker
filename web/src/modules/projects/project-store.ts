import type { EditLog } from '../engine';

/** What the Recent projects list shows. Times are milliseconds since 1970. */
export interface ProjectSummary {
  readonly id: string;
  /**
   * The id of the applet that made the project, and so whose list it's in
   * (SPEC "Saved projects"). Projects saved before it existed are flat art's.
   */
  readonly applet: string;
  readonly name: string;
  readonly createdAt: number;
  readonly updatedAt: number;
}

/**
 * The user's work, as the applet that made the project defines it:
 * everything else is recomputed from it and the original file. The store
 * keeps it as given; the applet's engine checks it when the project opens.
 */
export interface ProjectWork {
  /** The applet's own settings (flat art's `Settings`, acrylic's `AcrylicSettings`). */
  readonly settings: object;
  /**
   * Flat art's colour-mapping edits, with the undo position. Applets with
   * no edit log, such as acrylic, leave it out.
   */
  readonly edits?: EditLog;
}

export interface NewProject extends ProjectWork {
  readonly applet: string;
  readonly name: string;
  /** The uploaded file, unchanged; its `type` is the MIME type. */
  readonly image: Blob;
}

/** A stored project, with the work of type `W` its applet saved. */
export type SavedProject<W extends ProjectWork = ProjectWork> = ProjectSummary &
  W & {
    readonly image: Blob;
  };

/**
 * Where projects are kept (SPEC "Saved projects"). Derived data (label
 * maps, meshes, exports) is never stored.
 *
 * Every call may reject with `StorageFullError`, or with
 * `StorageUnavailableError` when `available` is false. A call naming a
 * project that isn't stored rejects with `ProjectNotFoundError`.
 */
export interface ProjectStore {
  /** False where the browser blocks storage (private windows, settings). */
  readonly available: boolean;
  /** Every applet's projects, newest change first. */
  list(): Promise<ProjectSummary[]>;
  create(project: NewProject): Promise<ProjectSummary>;
  /** Saves the work and moves the project to the top of the list. */
  save(id: string, work: ProjectWork): Promise<void>;
  rename(id: string, name: string): Promise<void>;
  load(id: string): Promise<SavedProject>;
  /** Just the project's image, for its card. */
  image(id: string): Promise<Blob>;
  remove(id: string): Promise<void>;
}

/** The browser's storage quota is used up. */
export class StorageFullError extends Error {
  constructor(options?: ErrorOptions) {
    super('Browser storage is full', options);
    this.name = 'StorageFullError';
  }
}

/** No project is stored under that id: it was deleted, or never existed. */
export class ProjectNotFoundError extends Error {
  constructor(options?: ErrorOptions) {
    super('That project no longer exists', options);
    this.name = 'ProjectNotFoundError';
  }
}

/** The browser won't let the app store anything. */
export class StorageUnavailableError extends Error {
  constructor(options?: ErrorOptions) {
    super('Browser storage is unavailable', options);
    this.name = 'StorageUnavailableError';
  }
}
