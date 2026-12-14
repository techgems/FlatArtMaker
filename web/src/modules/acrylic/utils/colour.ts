import type { Rgb } from '../../engine';

/** `#rrggbb`, which names a colour in the pre-screen. */
export function hexOf({ r, g, b }: Rgb): string {
  return `#${[r, g, b].map((v) => v.toString(16).padStart(2, '0')).join('')}`;
}

/** A share of the art's area as a whole percentage, never "0%" for a colour that shows. */
export function percent(share: number): string {
  const value = Math.round(share * 100);
  return value === 0 && share > 0 ? '<1%' : `${value}%`;
}
