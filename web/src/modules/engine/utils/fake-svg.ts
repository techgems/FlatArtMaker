import type { RgbaPixels } from '../types';

/** The longest side an SVG is rasterised to, as in the real engine. */
const SVG_SIDE = 1024;

/**
 * A tiny SVG reader for the fake engines: the view box, and `<rect>`s with
 * a hex `fill`, drawn in order. Text is refused, as the real engine
 * refuses it.
 */
export function rasterizeSvg(svg: Uint8Array): RgbaPixels {
  const text = new TextDecoder().decode(svg);
  if (/<text[\s>]/.test(text)) throw new Error('This SVG uses text, which can’t be printed.');
  const box = /viewBox="([^"]*)"/
    .exec(text)?.[1]
    ?.trim()
    .split(/[\s,]+/)
    .map(Number);
  const [vw = NaN, vh = NaN] = box?.slice(2) ?? [];
  if (!(vw > 0 && vh > 0)) throw new Error('This file couldn’t be read as an SVG');
  const k = SVG_SIDE / Math.max(vw, vh);
  const [width, height] = [Math.ceil(vw * k), Math.ceil(vh * k)];
  const data = new Uint8Array(width * height * 4);
  for (const [, attributes = ''] of text.matchAll(/<rect\b([^>]*)>/g)) {
    const attr = (name: string): string | undefined =>
      new RegExp(`\\b${name}="([^"]*)"`).exec(attributes)?.[1];
    const fill = attr('fill') ?? '#000000';
    if (!/^#[0-9a-f]{6}$/i.test(fill)) continue;
    const rgba = [1, 3, 5].map((i) => parseInt(fill.slice(i, i + 2), 16)).concat(255);
    const at = (name: string): number => Number(attr(name) ?? 0) * k;
    const [x, y] = [at('x'), at('y')];
    const [x0, y0] = [Math.round(x), Math.round(y)];
    const [x1, y1] = [Math.round(x + at('width')), Math.round(y + at('height'))];
    for (let py = Math.max(0, y0); py < Math.min(height, y1); py++) {
      for (let px = Math.max(0, x0); px < Math.min(width, x1); px++) {
        data.set(rgba, (py * width + px) * 4);
      }
    }
  }
  return { width, height, data };
}

/** Runs `fn` as a promise, so a throw becomes a rejection, as in the real clients. */
export function attempt<T>(fn: () => T): Promise<T> {
  return new Promise((resolve) => resolve(fn()));
}
