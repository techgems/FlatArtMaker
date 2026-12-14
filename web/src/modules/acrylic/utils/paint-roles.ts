import type { Rgb, Role } from '../../engine';

type Channels = readonly [number, number, number];

/** Lines print black and the base white (spec, "Goal"). */
const ROLE_RGB: Readonly<Record<Role, Channels>> = {
  lines: [0, 0, 0],
  base: [255, 255, 255],
};

/** Black's highlight: black wouldn't show on the black lines, so the theme's cyan. */
const BLACK_HIGHLIGHT: Channels = [34, 211, 238];

/** The colour under the pointer or in focus, and what its cells are drawn in. */
export interface Highlight {
  readonly label: number;
  readonly rgb: Channels;
}

/** A colour is highlighted in itself, so the user sees which one it is; black in cyan. */
export function highlightOf(label: number, { r, g, b }: Rgb): Highlight {
  const black = r === 0 && g === 0 && b === 0;
  return { label, rgb: black ? BLACK_HIGHLIGHT : [r, g, b] };
}

/**
 * Draws the detected label map as the print will be: each colour's cells in
 * its role's black or white, outside left transparent. The `highlight`
 * colour's cells are drawn in its own colour, so the user sees where it is.
 * `out` is RGBA, four bytes per label.
 */
export function paintRoles(
  labels: Uint16Array,
  outside: number,
  roles: readonly Role[],
  highlight: Highlight | null,
  out: Uint8ClampedArray,
): void {
  for (let i = 0; i < labels.length; i++) {
    const label = labels[i] ?? outside;
    const role = label === outside ? undefined : roles[label];
    const at = i * 4;
    if (role === undefined) {
      out[at + 3] = 0;
      continue;
    }
    const rgb = label === highlight?.label ? highlight.rgb : ROLE_RGB[role];
    out[at] = rgb[0];
    out[at + 1] = rgb[1];
    out[at + 2] = rgb[2];
    out[at + 3] = 255;
  }
}
