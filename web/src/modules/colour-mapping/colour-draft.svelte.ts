import type { Rgb } from '../engine';
import { fromHex, toHex } from './utils/colour';

/**
 * A colour being chosen before it's added: the swatch and hex field edit
 * it, and only OK uses it.
 */
export class ColourDraft {
  /** What's in the hex field, possibly half-typed. */
  text = $state('#808080');

  constructor(start: Rgb = { r: 128, g: 128, b: 128 }) {
    this.text = toHex(start);
  }

  /** The colour, or `null` while the hex field doesn't hold one. */
  get colour(): Rgb | null {
    return fromHex(this.text);
  }

  /** `#rrggbb` for the swatch: the last valid colour if the field is mid-edit. */
  get hex(): string {
    return this.colour ? toHex(this.colour) : '#808080';
  }
}
