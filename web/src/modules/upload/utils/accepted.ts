/** The only file type the app reads (SPEC "UI"): a finished colour SVG. */
export const SVG_TYPE = 'image/svg+xml';

/** Whether `file` is an SVG. Some systems give one no type, so then its name counts. */
export function isSvg(file: File): boolean {
  return file.type === SVG_TYPE || (file.type === '' && /\.svg$/i.test(file.name));
}

/** `file` with the SVG type, so the saved original carries it (SPEC "Flat-art projects"). */
export function asSvgFile(file: File): File {
  return file.type === SVG_TYPE ? file : new File([file], file.name, { type: SVG_TYPE });
}

/** Why `file` was refused, and where to turn an image into an SVG. */
export function refusal(file: File): string {
  return (
    `${file.name} isn’t an SVG. Only SVG files are accepted: vectorise an image first, ` +
    'for example in Affinity (Vector → Image Trace) or Inkscape (Path → Trace Bitmap).'
  );
}
