/**
 * Why `file` was refused: the applet takes SVGs only until image input
 * comes (task 44), and where to turn line art into one.
 */
export function acrylicRefusal(file: File): string {
  return (
    `${file.name} isn’t an SVG. SVG only, for now: trace your line art into an SVG first, ` +
    'for example in Inkscape (Path → Trace Bitmap).'
  );
}

/**
 * Shown instead of opening an SVG whose colours need choosing, until the
 * colour pre-screen comes (task 45).
 */
export const NEEDS_CHOICE =
  'This SVG has more than two colours, or none dark enough to read as lines. Choosing which ' +
  'colours are lines and which are base comes later: for now, use black-and-white art.';
