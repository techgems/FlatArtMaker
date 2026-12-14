import type {
  AcrylicEngineClient,
  AcrylicReport,
  AcrylicSettings,
  ArtBounds,
  ColourInventory,
  Verdict,
} from '../engine';
import { fileStem } from '../session';
import { withAcrylicDefaults, withFixedSettings } from './utils/defaults';

export type AcrylicPhase = 'empty' | 'loading' | 'ready' | 'failed';

/** `building`: the model on screen is out of date and a new one is coming. */
export type AcrylicProgress = 'idle' | 'building';

/** The detected label map's size and its outside label, for drawing it. */
export interface LabelMapShape {
  readonly width: number;
  readonly height: number;
  /** Cells with this label are outside the piece; any other is a colour's index. */
  readonly outside: number;
}

/**
 * The user's own work on an SVG: what a saved project brings back
 * (`specs/acrylic-flat-to-paint.md`, "Saved projects"). The colour roles
 * are in the settings; there is no edit log.
 */
export interface AcrylicWork {
  readonly settings: AcrylicSettings;
}

export interface AcrylicSessionOptions {
  /** How long the settings must stay unchanged before the engine re-runs. */
  readonly delayMs?: number;
  /** Called after every change the user makes, with the work as it now stands. */
  readonly onchange?: (work: AcrylicWork) => void;
}

function message(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

/**
 * The acrylic applet's SVG being worked on: its settings, the colour
 * inventory with its verdict, and the latest model. Changes show at once;
 * the engine catches up once they stop changing, re-running only the stages
 * they affect. Nothing is built while the verdict is `needsChoice`: the
 * user chooses the colour roles first.
 */
export class AcrylicSession {
  phase = $state<AcrylicPhase>('empty');
  progress = $state<AcrylicProgress>('idle');
  /** The file's name without its extension; names the downloads. */
  name = $state('');
  /** The uploaded SVG, for the Original tab. */
  originalUrl = $state<string | null>(null);
  bounds = $state.raw<ArtBounds | null>(null);
  /** The shape of `client.detectedLabels()`, which the pre-screen draws. */
  labelMap = $state.raw<LabelMapShape | null>(null);
  settings = $state.raw<AcrylicSettings | null>(null);
  /** The colours with their roles under the current settings. */
  inventory = $state.raw<ColourInventory | null>(null);
  /** The latest model's size, parts and colour warning; `null` until one is built. */
  report = $state.raw<AcrylicReport | null>(null);
  error = $state<string | null>(null);

  readonly client: AcrylicEngineClient;
  readonly #delayMs: number;
  readonly #onchange: (work: AcrylicWork) => void;
  #timer: ReturnType<typeof setTimeout> | undefined;
  /** Bumped by every change; results from an older one are dropped. */
  #generation = 0;

  constructor(client: AcrylicEngineClient, options: AcrylicSessionOptions = {}) {
    this.client = client;
    this.#delayMs = options.delayMs ?? 250;
    this.#onchange = options.onchange ?? (() => undefined);
  }

  /** Whether the model can be built, or the user must choose colour roles first. */
  get verdict(): Verdict | null {
    return this.inventory?.verdict ?? null;
  }

  /** A change is waiting or running. */
  get updating(): boolean {
    return this.progress !== 'idle';
  }

  /** The work as it stands, once an SVG is open. */
  get work(): AcrylicWork | null {
    return this.settings === null ? null : { settings: this.settings };
  }

  /**
   * Opens the SVG `file`: with the app's defaults (`ACRYLIC_DEFAULTS`) and no roles, or with `saved`
   * work. Saved settings the engine no longer accepts give way to the
   * defaults, and the user is told. Resolves once the SVG is in; the model
   * follows, tracked by `progress`, if the verdict is `ready`.
   */
  async open(file: File, saved?: AcrylicWork): Promise<void> {
    this.close();
    const generation = this.#generation;
    this.phase = 'loading';
    this.name = fileStem(file.name);
    this.originalUrl = URL.createObjectURL(file);
    try {
      const info = await this.client.loadSvg(new Uint8Array(await file.arrayBuffer()));
      // The app's defaults differ from the engine's; the roles, and so the
      // inventory, stay as loaded.
      let settings = withAcrylicDefaults(info.settings, info.bounds);
      await this.client.setSettings(settings);
      let inventory = info.inventory;
      let warning: string | null = null;
      if (saved) {
        try {
          const savedSettings = withFixedSettings(saved.settings);
          await this.client.setSettings(savedSettings);
          settings = savedSettings;
          inventory = await this.client.inventory();
        } catch (cause) {
          warning = `The saved settings couldn’t be used, so the defaults are back: ${message(cause)}`;
        }
      }
      if (generation !== this.#generation) return;
      this.bounds = info.bounds;
      this.labelMap = { width: info.width, height: info.height, outside: info.outside };
      this.settings = settings;
      this.inventory = inventory;
      this.error = warning;
      this.phase = 'ready';
    } catch (cause) {
      if (generation !== this.#generation) return;
      this.error = message(cause);
      this.phase = 'failed';
      return;
    }
    this.progress = 'building';
    void this.#build(generation);
  }

  /** New settings: heights, size or colour roles. Holes in the base stay filled. */
  update(change: AcrylicSettings): void {
    if (this.phase !== 'ready') return;
    const settings = withFixedSettings(change);
    this.settings = settings;
    // Anything still running is for older work now.
    this.#generation++;
    this.progress = 'building';
    clearTimeout(this.#timer);
    this.#timer = setTimeout(() => void this.#apply(), this.#delayMs);
    this.#onchange({ settings });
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
    this.labelMap = null;
    this.settings = null;
    this.inventory = null;
    this.report = null;
    this.error = null;
  }

  /** Sends the current settings; the engine skips the stages they don't affect. */
  async #apply(): Promise<void> {
    const generation = this.#generation;
    const settings = this.settings;
    if (settings === null) return;
    const shown = await this.#build(generation, () => this.client.setSettings(settings));
    if (shown) this.error = null;
  }

  /**
   * Runs `prepare`, then reads the inventory and, if the verdict allows,
   * builds the model, unless newer work came along meanwhile. True if the
   * results were shown.
   */
  async #build(generation: number, prepare?: () => Promise<void>): Promise<boolean> {
    const current = (): boolean => generation === this.#generation;
    try {
      await prepare?.();
      const inventory = await this.client.inventory();
      if (!current()) return false;
      this.inventory = inventory;
      if (inventory.verdict !== 'ready') {
        this.report = null;
        return true;
      }
      const report = await this.client.report();
      if (!current()) return false;
      this.report = report;
      this.inventory = report.inventory;
      return true;
    } catch (cause) {
      if (current()) this.error = message(cause);
      return false;
    } finally {
      if (current()) this.progress = 'idle';
    }
  }
}
