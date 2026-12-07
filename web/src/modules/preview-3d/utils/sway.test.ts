import { describe, expect, it } from 'vitest';
import { type SwayOptions, swayAt } from './sway';

const OPTIONS: SwayOptions = { azimuthDegrees: 12, elevationDegrees: 5, cycleSeconds: 30 };
const RADIANS = Math.PI / 180;

describe('swayAt', () => {
  it('starts level, at the top of the elevation swing', () => {
    const { azimuth, elevation } = swayAt(0, OPTIONS);
    expect(azimuth).toBe(0);
    expect(elevation).toBeCloseTo(5 * RADIANS);
  });

  it('reaches each limit a quarter and three quarters of the way round', () => {
    expect(swayAt(7500, OPTIONS).azimuth).toBeCloseTo(12 * RADIANS);
    expect(swayAt(22_500, OPTIONS).azimuth).toBeCloseTo(-12 * RADIANS);
  });

  it('never swings past the limits it was given', () => {
    for (let ms = 0; ms <= 60_000; ms += 137) {
      const { azimuth, elevation } = swayAt(ms, OPTIONS);
      expect(Math.abs(azimuth)).toBeLessThanOrEqual(12 * RADIANS + 1e-9);
      expect(Math.abs(elevation)).toBeLessThanOrEqual(5 * RADIANS + 1e-9);
    }
  });

  it('comes back to where it started after one cycle', () => {
    const start = swayAt(0, OPTIONS);
    const round = swayAt(30_000, OPTIONS);
    expect(round.azimuth).toBeCloseTo(start.azimuth);
    expect(round.elevation).toBeCloseTo(start.elevation);
  });

  it('is absolute, so a gap in the frames does not shift the motion', () => {
    const early = swayAt(12_345, OPTIONS);
    const late = swayAt(12_345 + 30_000, OPTIONS);
    expect(late.azimuth).toBeCloseTo(early.azimuth);
    expect(late.elevation).toBeCloseTo(early.elevation);
  });
});
