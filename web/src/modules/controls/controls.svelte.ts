import type { Advanced, ArtBounds, ColourPreview, Settings } from '../engine';
import { fit } from './utils/clamp';
import { LIMITS, type Limit } from './utils/limits';
import { longestSide, printSize, scaleFor, type PrintSize, type SizeSide } from './utils/size';

/** Where the controls read settings from and send changes to (the session). */
export interface SettingsSource {
  readonly settings: Settings | null;
  readonly bounds: ArtBounds | null;
  /** The latest colour mapping: how many colours were detected. */
  readonly colours: ColourPreview | null;
  update(settings: Settings): void;
}

/**
 * The left panel's values, and the rules between them: limits, the locked
 * aspect ratio, B = 0 meaning no base, and the colour count's range. Every
 * change becomes a whole new `Settings`.
 */
export class Controls {
  readonly #source: SettingsSource;

  constructor(source: SettingsSource) {
    this.#source = source;
  }

  get ready(): boolean {
    return this.#source.settings !== null && this.#source.bounds !== null;
  }

  get colourHeight(): number {
    return this.#settings().colourHeight;
  }

  /** 0 when there is no base. */
  get baseHeight(): number {
    return this.#settings().baseHeight ?? 0;
  }

  /** B = 0: the base-only controls are disabled. */
  get noBase(): boolean {
    return this.baseHeight === 0;
  }

  get size(): PrintSize {
    return printSize(this.#settings().scale, this.#bounds());
  }

  get longestSide(): number {
    return longestSide(this.#settings().scale, this.#bounds());
  }

  /** How many colours detection found; `null` until the first mapping arrives. */
  get detectedCount(): number | null {
    return this.#source.colours?.mapped.detected.colours.length ?? null;
  }

  /** Output colours: 1 to the number of detected colours (SPEC "UI", Advanced). */
  get outputColoursLimit(): Limit {
    return { min: 1, max: Math.max(1, this.detectedCount ?? 1), step: 1 };
  }

  /** The colour count in effect: the one set, else (and at most) the number of detected colours. */
  get outputColours(): number {
    const top = this.outputColoursLimit.max;
    return Math.min(this.#settings().advanced.outputColours ?? top, top);
  }

  get curveTolerance(): number {
    return this.#settings().advanced.curveTolerance;
  }

  get fillBaseHoles(): boolean {
    return this.#settings().advanced.fillBaseHoles;
  }

  setColourHeight(value: number): void {
    const colourHeight = fit(value, LIMITS.colourHeight);
    if (colourHeight !== null) this.#update({ colourHeight });
  }

  setBaseHeight(value: number): void {
    const base = fit(value, LIMITS.baseHeight);
    if (base !== null) this.#update({ baseHeight: base === 0 ? undefined : base });
  }

  setSize(side: SizeSide, mm: number): void {
    const scale = scaleFor(side, mm, this.#bounds());
    if (scale !== null) this.#update({ scale });
  }

  /**
   * Sets the colour count. At the number of detected colours it's unset
   * again, as for a new project: nothing merges.
   */
  setOutputColours(value: number): void {
    if (this.detectedCount === null) return;
    const limit = this.outputColoursLimit;
    const count = fit(value, limit);
    if (count !== null) {
      this.#updateAdvanced({ outputColours: count === limit.max ? undefined : count });
    }
  }

  setCurveTolerance(value: number): void {
    const curveTolerance = fit(value, LIMITS.curveTolerance);
    if (curveTolerance !== null) this.#updateAdvanced({ curveTolerance });
  }

  setFillBaseHoles(on: boolean): void {
    this.#updateAdvanced({ fillBaseHoles: on });
  }

  #settings(): Settings {
    const settings = this.#source.settings;
    if (settings === null) throw new Error('No SVG is open');
    return settings;
  }

  #bounds(): ArtBounds {
    const bounds = this.#source.bounds;
    if (bounds === null) throw new Error('No SVG is open');
    return bounds;
  }

  #update(change: Partial<Settings>): void {
    this.#source.update({ ...this.#settings(), ...change });
  }

  #updateAdvanced(change: Partial<Advanced>): void {
    const settings = this.#settings();
    this.#update({ advanced: { ...settings.advanced, ...change } });
  }
}
