import type {
  ArtBounds,
  ColourPreview,
  EditLog,
  EngineClient,
  Previews,
  Settings,
} from '../engine';
import { fileStem } from './utils/file-stem';

export type SessionPhase = 'empty' | 'loading' | 'ready' | 'failed';

/**
 * How far the engine has caught up with the work. `colours`: the colour
 * mapping and everything after it are out of date. `outputs`: the mapping is
 * current; the border map and outputs are still coming.
 */
export type SessionProgress = 'idle' | 'colours' | 'outputs';

/** Which results a part of the screen shows. */
export type SessionStage = 'colours' | 'outputs';

/** The user's own work on an SVG: what a saved project brings back. */
export interface SessionWork {
  readonly settings: Settings;
  readonly edits: EditLog;
}

export interface SessionOptions {
  /** How long settings and edits must stay unchanged before the engine re-runs. */
  readonly delayMs?: number;
  /** Called after every change the user makes, with the work as it now stands. */
  readonly onchange?: (work: SessionWork) => void;
}

const NO_EDITS: EditLog = { ops: [], position: 0 };

function message(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/**
 * The SVG being worked on: its settings and edits, and the engine's
 * latest results. Changes show at once; the engine catches up once they
 * stop changing, and re-runs only the stages they affect. Each change shows
 * the mapped colours first; the border map and outputs follow.
 */
export class Session {
  phase = $state<SessionPhase>('empty');
  progress = $state<SessionProgress>('idle');
  /** The file's name without its extension; names the downloads. */
  name = $state('');
  /** The uploaded SVG, for the Original tab. */
  originalUrl = $state<string | null>(null);
  bounds = $state.raw<ArtBounds | null>(null);
  settings = $state.raw<Settings | null>(null);
  edits = $state.raw<EditLog>(NO_EDITS);
  /** The latest colour mapping: there before the full results. */
  colours = $state.raw<ColourPreview | null>(null);
  /** The latest full results; `null` until the first ones after opening. */
  previews = $state.raw<Previews | null>(null);
  error = $state<string | null>(null);

  readonly client: EngineClient;
  readonly #delayMs: number;
  readonly #onchange: (work: SessionWork) => void;
  #timer: ReturnType<typeof setTimeout> | undefined;
  /** Bumped by every change; results from an older one are dropped. */
  #generation = 0;

  constructor(client: EngineClient, options: SessionOptions = {}) {
    this.client = client;
    this.#delayMs = options.delayMs ?? 250;
    this.#onchange = options.onchange ?? (() => undefined);
  }

  /** A change is waiting or running. */
  get updating(): boolean {
    return this.progress !== 'idle';
  }

  /** Whether what `stage` shows is out of date or not there yet. */
  pending(stage: SessionStage): boolean {
    return stage === 'colours' ? this.progress === 'colours' : this.progress !== 'idle';
  }

  /** The work as it stands, once an SVG is open. */
  get work(): SessionWork | null {
    return this.settings === null ? null : { settings: this.settings, edits: this.edits };
  }

  /**
   * Opens the SVG `file`: with the default settings and no edits, or with
   * `saved` work. The engine migrates older saved settings; ones it no
   * longer accepts give way to the defaults, and the user is told. Resolves
   * once the SVG is in, so the workspace can show; the results follow,
   * tracked by `progress`.
   */
  async open(file: File, saved?: SessionWork): Promise<void> {
    this.close();
    const generation = this.#generation;
    this.phase = 'loading';
    this.name = fileStem(file.name);
    this.originalUrl = URL.createObjectURL(file);
    try {
      const info = await this.client.loadSvg(new Uint8Array(await file.arrayBuffer()));
      let settings = info.settings;
      let warning: string | null = null;
      if (saved) {
        try {
          await this.client.setSettings(saved.settings);
          settings = saved.settings;
        } catch (cause) {
          warning = `The saved settings couldn’t be used, so the defaults are back: ${message(cause)}`;
        }
        await this.client.applyEdits(saved.edits);
      }
      if (generation !== this.#generation) return;
      this.bounds = info.bounds;
      this.settings = settings;
      this.edits = saved?.edits ?? NO_EDITS;
      this.error = warning;
      this.phase = 'ready';
    } catch (cause) {
      if (generation !== this.#generation) return;
      this.error = message(cause);
      this.phase = 'failed';
      return;
    }
    this.progress = 'colours';
    void this.#generate(generation);
  }

  update(settings: Settings): void {
    if (this.phase !== 'ready') return;
    this.settings = settings;
    this.#changed();
  }

  /** Replaces the edit log (colour-mapping edits and the undo position). */
  applyEdits(edits: EditLog): void {
    if (this.phase !== 'ready') return;
    this.edits = edits;
    this.#changed();
  }

  /** Back to the upload screen. */
  close(): void {
    clearTimeout(this.#timer);
    this.#generation++;
    if (this.originalUrl !== null) URL.revokeObjectURL(this.originalUrl);
    this.originalUrl = null;
    this.phase = 'empty';
    this.progress = 'idle';
    this.name = '';
    this.bounds = null;
    this.settings = null;
    this.edits = NO_EDITS;
    this.colours = null;
    this.previews = null;
    this.error = null;
  }

  #changed(): void {
    // Anything still running is for older work now.
    this.#generation++;
    this.progress = 'colours';
    clearTimeout(this.#timer);
    this.#timer = setTimeout(() => void this.#apply(), this.#delayMs);
    const work = this.work;
    if (work) this.#onchange(work);
  }

  /** Sends the current settings and edits; the engine skips what hasn't changed. */
  async #apply(): Promise<void> {
    const generation = this.#generation;
    const work = this.work;
    if (work === null) return;
    const shown = await this.#generate(generation, async () => {
      await this.client.setSettings(work.settings);
      await this.client.applyEdits(work.edits);
    });
    if (shown) this.error = null;
  }

  /**
   * Runs `prepare`, then shows the mapped colours and then the full
   * results, unless newer work came along meanwhile. True if all were shown.
   */
  async #generate(generation: number, prepare?: () => Promise<void>): Promise<boolean> {
    const current = (): boolean => generation === this.#generation;
    try {
      await prepare?.();
      const colours = await this.client.colourPreview();
      if (!current()) return false;
      this.colours = colours;
      this.progress = 'outputs';
      const previews = await this.client.previews();
      if (!current()) return false;
      this.previews = previews;
      this.colours = { mapped: previews.mapped, droppedEdits: previews.report.droppedEdits };
      return true;
    } catch (cause) {
      if (current()) this.error = message(cause);
      return false;
    } finally {
      if (current()) this.progress = 'idle';
    }
  }
}
