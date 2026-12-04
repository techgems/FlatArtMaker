import { describe, expect, it } from 'vitest';
import { pixelToHex } from './theme-colour';

describe('pixelToHex', () => {
  it('writes the RGB channels as two hex digits each and ignores alpha', () => {
    expect(pixelToHex(new Uint8ClampedArray([0x1a, 0x05, 0xff, 0x80]))).toBe('#1a05ff');
  });

  it('rounds and clamps out-of-range channels', () => {
    expect(pixelToHex([-3, 127.6, 300])).toBe('#0080ff');
  });

  it('treats missing channels as zero', () => {
    expect(pixelToHex([255])).toBe('#ff0000');
  });
});
