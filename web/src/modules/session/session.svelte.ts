import { decodeImage } from '../engine';
import type {
  ArtBounds,
  ColourPreview,
  EditLog,
  EngineClient,
  Previews,
  RgbaPixels,
  Settings,
} from '../engine';
import { fileStem } from './utils/file-stem';

export type SessionPhase = 'empty' | 'loading' | 'ready' | 'failed';

/**
 * How far the engine has caught up with the work. `colours`: the colour
 * mapping and everything after it are out of date. `outputs`: the mapping is
 * current; the trace and outputs are still coming.
 */
export type SessionProgress = 'idle' | 'colours' | 'outputs';

/** Which results a part of the screen shows. */
export type SessionStage = 'colours' | 'outputs';

/** What the open project starts from: an image, or a finished SVG. */
export type SessionSource = 'image' | 'svg';

/** Whether `file` is an SVG (SPEC "SVG import"), by type or by name. */
export function isSvgFile(file: File): boolean {
  return file.type === 'image/svg+xml' || /\.svg$/i.test(file.name);
}

/** The user's own work on an image: what a saved project brings back. */
export interface SessionWork {
  readonly settings: Settings;
  readonly edits: EditLog;
}

export interface SessionOptions {
  /** Defaults to the browser decoder; tests pass their own. */
  readonly decode?: (file: Blob) => Promise<RgbaPixels>;
  /** How long settings and edits must stay unchanged before the engine re-runs. */
  readonly delayMs?: number;
  /** Called after every change the user makes, with the work as it now stands. */
  readonly onchange?: (work: SessionWork) => void;
}

/** What the engine gives back after any change. */
interface Results {
  readonly previews: Previews;
  readonly svg: Uint8Array;
}

const NO_EDITS: EditLog = { ops: [], position: 0 };

function message(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/**
 * The image being worked on: its settings and edits, and the engine's
 * latest results. Changes show at once; the engine catches up once they
 * stop changing, and re-runs only the stages they affect. Each change shows
 * the mapped colours first; the trace and outputs follow.
 */
export class Session {
  phase = $state<SessionPhase>('empty');
  /** What the open project starts from; settings for pixels don't apply to an SVG. */
  source = $state<SessionSource>('image');
  progress = $state<SessionProgress>('idle');
  /** The image file's name without its extension; names the downloads. */
  name = $state('');
  imageUrl = $state<string | null>(null);
  svgUrl = $state<string | null>(null);
  bounds = $state.raw<ArtBounds | null>(null);
  settings = $state.raw<Settings | null>(null);
  edits = $state.raw<EditLog>(NO_EDITS);
  /** The latest colour mapping: there before tracing finishes. */
  colours = $state.raw<ColourPreview | null>(null);
  /** The latest traced results; `null` until the first trace after opening. */
  previews = $state.raw<Previews | null>(null);
  error = $state<string | null>(null);

  readonly client: EngineClient;
  readonly #decode: (file: Blob) => Promise<RgbaPixels>;
  readonly #delayMs: number;
  readonly #onchange: (work: SessionWork) => void;
  #timer: ReturnType<typeof setTimeout> | undefined;
  /** Bumped by every change; results from an older one are dropped. */
  #generation = 0;

  constructor(client: EngineClient, options: SessionOptions = {}) {
    this.client = client;
    this.#decode = options.decode ?? decodeImage;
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

  /** The work as it stands, once an image is open. */
  get work(): SessionWork | null {
    return this.settings === null ? null : { settings: this.settings, edits: this.edits };
  }

  /**
   * Opens `file`: with the default settings and no edits, or with `saved`
   * work. Saved settings the engine no longer accepts give way to the
   * defaults, and the user is told. Resolves once the image is in, so
   * the workspace can show; the results follow, tracked by `progress`.
   */
  async open(file: File, saved?: SessionWork): Promise<void> {
    this.close();
    const generation = this.#generation;
    this.phase = 'loading';
    this.source = isSvgFile(file) ? 'svg' : 'image';
    this.name = fileStem(file.name);
    this.imageUrl = URL.createObjectURL(file);
    try {
      const info =
        this.source === 'svg'
          ? await this.client.loadSvg(new Uint8Array(await file.arrayBuffer()))
          : await this.client.loadImage(await this.#decode(file));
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
    this.#setUrl('imageUrl', null);
    this.#setUrl('svgUrl', null);
    this.phase = 'empty';
    this.source = 'image';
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
      const results = await this.#results();
      if (!current()) return false;
      this.#show(results);
      return true;
    } catch (cause) {
      if (current()) this.error = message(cause);
      return false;
    } finally {
      if (current()) this.progress = 'idle';
    }
  }

  async #results(): Promise<Results> {
    const previews = await this.client.previews();
    const svg = await this.client.exportSvg(this.name);
    return { previews, svg };
  }

  #show({ previews, svg }: Results): void {
    this.previews = previews;
    this.colours = { mapped: previews.mapped, droppedEdits: previews.report.droppedEdits };
    // Copied so the bytes sit in a plain ArrayBuffer, which Blob requires.
    const blob = new Blob([new Uint8Array(svg)], { type: 'image/svg+xml' });
    this.#setUrl('svgUrl', URL.createObjectURL(blob));
  }

  #setUrl(key: 'imageUrl' | 'svgUrl', url: string | null): void {
    const old = this[key];
    if (old !== null) URL.revokeObjectURL(old);
    this[key] = url;
  }
}
