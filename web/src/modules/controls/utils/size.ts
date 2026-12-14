import type { ArtBounds } from '../../engine';
import { LIMITS } from './limits';

/** The printed size of the art, in mm. */
export interface PrintSize {
  readonly x: number;
  readonly y: number;
}

/** Which size the user set: a box, or the slider (the longest side). */
export type SizeSide = 'x' | 'y' | 'longest';

/** The longest side's range, in mm. No `max` means no upper limit. */
export interface SizeLimit {
  readonly min: number;
  readonly max?: number;
}

/** What the size control shows and sets: each applet's controls give it. */
export interface SizeSource {
  readonly size: PrintSize;
  readonly longestSide: number;
  setSize(side: SizeSide, mm: number): void;
}

export function printSize(scale: number, bounds: ArtBounds): PrintSize {
  return { x: scale * bounds.width, y: scale * bounds.height };
}

export function longestSide(scale: number, bounds: ArtBounds): number {
  return scale * Math.max(bounds.width, bounds.height);
}

/**
 * The mm per source pixel that makes `side` `mm` long. The other side
 * follows from the art's aspect ratio, which can't change; the longest
 * side stays within `limit`. `null` for something that isn't a size.
 */
export function scaleFor(
  side: SizeSide,
  mm: number,
  bounds: ArtBounds,
  limit: SizeLimit = LIMITS.longestSide,
): number | null {
  if (!Number.isFinite(mm) || mm <= 0) return null;
  const longest = Math.max(bounds.width, bounds.height);
  const pixels = { x: bounds.width, y: bounds.height, longest };
  const scale = mm / pixels[side];
  const max = limit.max ?? Number.POSITIVE_INFINITY;
  return Math.min(max, Math.max(limit.min, scale * longest)) / longest;
}

/** A length shown to 0.01 mm. */
export function roundMm(mm: number): number {
  return Math.round(mm * 100) / 100;
}
