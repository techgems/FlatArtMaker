/** What a token resolves to when the browser can't paint it. */
const FALLBACK = '#000000';

/** `#rrggbb` for a pixel's first three channels (0–255, sRGB). */
export function pixelToHex(pixel: ArrayLike<number>): string {
  let hex = '#';
  for (let channel = 0; channel < 3; channel++) {
    const value = Math.round(Math.min(255, Math.max(0, pixel[channel] ?? 0)));
    hex += value.toString(16).padStart(2, '0');
  }
  return hex;
}

/**
 * The sRGB hex colour of a theme colour token (e.g. `--background`) as seen
 * from `element`. The tokens are oklch, which three.js can't parse, so this
 * paints the token into a 1×1 canvas and reads the pixel back: the browser
 * does the conversion and the gamut mapping. Black if it can't be painted.
 */
export function resolveThemeColour(token: `--${string}`, element: Element): string {
  const value = getComputedStyle(element).getPropertyValue(token).trim();
  const context = document
    .createElement('canvas')
    .getContext('2d', { willReadFrequently: true, colorSpace: 'srgb' });
  if (value === '' || context === null) return FALLBACK;
  context.fillStyle = value;
  context.fillRect(0, 0, 1, 1);
  return pixelToHex(context.getImageData(0, 0, 1, 1).data);
}
