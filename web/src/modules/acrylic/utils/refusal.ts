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
