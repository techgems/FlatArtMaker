/** The MIME type of a flat-art project's original file (SPEC "Flat-art projects"). */
export const SVG_TYPE = 'image/svg+xml';

/**
 * Whether flat art still opens an original file of MIME type `type`.
 * Projects saved before 2026-11-28 may hold a PNG, JPG or WebP image: they
 * stay listed but no longer open. An SVG the system gave no type was saved
 * untyped, and only SVGs were ever accepted untyped, so no type counts as SVG.
 */
export function isSupportedOriginal(type: string): boolean {
  return type === SVG_TYPE || type === '';
}

const EXTENSIONS: Readonly<Record<string, string>> = {
  'image/png': 'png',
  'image/jpeg': 'jpg',
  'image/webp': 'webp',
  [SVG_TYPE]: 'svg',
};

/**
 * The name to download an original file as: the project's name, plus the
 * extension for `type` when the name has none (it may have been renamed).
 */
export function originalFileName(name: string, type: string): string {
  const extension = EXTENSIONS[type];
  if (extension === undefined || /\.[a-z0-9]+$/i.test(name)) return name;
  return `${name}.${extension}`;
}
