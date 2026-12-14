import type { AcrylicSettings, ArtBounds } from '../engine';
import {
  LIMITS,
  fit,
  longestSide,
  printSize,
  scaleFor,
  type Limit,
  type PrintSize,
  type SizeLimit,
  type SizeSide,
  type SizeSource,
} from '../controls';

/** Where the controls read settings from and send changes to (the session). */
export interface AcrylicSettingsSource {
  readonly settings: AcrylicSettings | null;
  readonly bounds: ArtBounds | null;
  update(settings: AcrylicSettings): void;
}

/** The acrylic controls' ranges (`specs/acrylic-flat-to-paint.md`, "Controls"). */
export const ACRYLIC_LIMITS = {
  /** C, the lines' height above the base: flat art's colour layer range, up to 5 mm (set by the user, 2026-12-14). */
  lineHeight: { ...LIMITS.colourHeight, max: 5 },
  /** B is never 0 here: the base is what gets painted, at least 1 mm. */
  baseHeight: { min: 1, max: 10, step: 0.05 },
} as const satisfies Record<string, Limit>;

/** The longest side: at least flat art's 20 mm, below which it won't print, and no maximum (set by the user, 2026-12-14). */
export const ACRYLIC_SIZE: SizeLimit = { min: LIMITS.longestSide.min };

/**
 * The left panel's values, and the rules between them: limits, a base of
 * at least 1 mm, and the locked aspect ratio. Every change becomes a whole
 * new `AcrylicSettings`; the colour roles are kept as they are.
 */
export class AcrylicControls implements SizeSource {
  readonly #source: AcrylicSettingsSource;

  constructor(source: AcrylicSettingsSource) {
    this.#source = source;
  }

  get ready(): boolean {
    return this.#source.settings !== null && this.#source.bounds !== null;
  }

  get lineHeight(): number {
    return this.#settings().lineHeight;
  }

  get baseHeight(): number {
    return this.#settings().baseHeight;
  }

  get size(): PrintSize {
    return printSize(this.#settings().scale, this.#bounds());
  }

  get longestSide(): number {
    return longestSide(this.#settings().scale, this.#bounds());
  }

  setLineHeight(value: number): void {
    const lineHeight = fit(value, ACRYLIC_LIMITS.lineHeight);
    if (lineHeight !== null) this.#update({ lineHeight });
  }

  setBaseHeight(value: number): void {
    const baseHeight = fit(value, ACRYLIC_LIMITS.baseHeight);
    if (baseHeight !== null) this.#update({ baseHeight });
  }

  setSize(side: SizeSide, mm: number): void {
    const scale = scaleFor(side, mm, this.#bounds(), ACRYLIC_SIZE);
    if (scale !== null) this.#update({ scale });
  }

  #settings(): AcrylicSettings {
    const settings = this.#source.settings;
    if (settings === null) throw new Error('No SVG is open');
    return settings;
  }

  #bounds(): ArtBounds {
    const bounds = this.#source.bounds;
    if (bounds === null) throw new Error('No SVG is open');
    return bounds;
  }

  #update(change: Partial<AcrylicSettings>): void {
    this.#source.update({ ...this.#settings(), ...change });
  }
}
