import { describe, expect, it } from 'vitest';
import { gridCell } from './grid-cell';

describe('gridCell', () => {
  it('rounds down to 1, 2 or 5 times a power of ten', () => {
    expect(gridCell(300)).toBe(20); // 37.5 target
    expect(gridCell(100)).toBe(10); // 12.5
    expect(gridCell(20)).toBe(2); // 2.5
    expect(gridCell(400)).toBe(50); // 50 exactly
  });

  it('keeps the cell at or under the target', () => {
    for (const size of [7, 19, 33, 64, 150, 299]) {
      expect(gridCell(size)).toBeLessThanOrEqual(size / 8);
    }
  });

  it('works for models smaller than a millimetre-scale cell', () => {
    expect(gridCell(0.8)).toBeCloseTo(0.1);
  });

  it('falls back to 10 for sizes that make no sense', () => {
    expect(gridCell(0)).toBe(10);
    expect(gridCell(-5)).toBe(10);
    expect(gridCell(Number.NaN)).toBe(10);
    expect(gridCell(Number.POSITIVE_INFINITY)).toBe(10);
  });
});
