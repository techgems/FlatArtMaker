import type { Rgb } from '../../engine';

/** Reads pixel colours from the original image, for the eyedropper. */
export interface ImageSampler {
  at(x: number, y: number): Rgb | null;
}

/** Decodes the image at `url` once and samples it. Straight alpha, no colour conversion. */
export async function sampleImage(url: string): Promise<ImageSampler> {
  const blob = await (await fetch(url)).blob();
  const bitmap = await createImageBitmap(blob, {
    premultiplyAlpha: 'none',
    colorSpaceConversion: 'none',
  });
  const { width, height } = bitmap;
  const canvas = new OffscreenCanvas(width, height);
  const context = canvas.getContext('2d');
  if (context === null) throw new Error('This browser has no 2D canvas');
  context.drawImage(bitmap, 0, 0);
  bitmap.close();
  const { data } = context.getImageData(0, 0, width, height);
  return {
    at(x, y) {
      if (x < 0 || y < 0 || x >= width || y >= height) return null;
      const i = (y * width + x) * 4;
      const [r = 0, g = 0, b = 0, a = 0] = data.subarray(i, i + 4);
      return a === 0 ? null : { r, g, b };
    },
  };
}
