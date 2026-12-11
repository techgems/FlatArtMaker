import { describe, expect, it } from 'vitest';
import type { AcrylicSettings, ArtBounds } from '../engine';
import { ACRYLIC_LIMITS, AcrylicControls } from './acrylic-controls.svelte';
import { acrylicRefusal } from './utils/refusal';

const bounds: ArtBounds = { x: 0, y: 0, width: 1000, height: 500 };
const roles = [{ colour: { l: 0.2, a: 0, b: 0 }, role: 'lines' as const }];

/** A session stand-in that keeps what it's given. */
function source(): {
  settings: AcrylicSettings;
  bounds: ArtBounds;
  update(s: AcrylicSettings): void;
} {
  return {
    settings: {
      version: 1,
      lineHeight: 1,
      baseHeight: 3.4,
      scale: 0.1,
      fillBaseHoles: true,
      curveTolerance: 0.02,
      roles,
    },
    bounds,
    update(settings) {
      this.settings = settings;
    },
  };
}

describe('AcrylicControls', () => {
  it('reads the settings', () => {
    const controls = new AcrylicControls(source());
    expect(controls.ready).toBe(true);
    expect([controls.lineHeight, controls.baseHeight, controls.fillBaseHoles]).toEqual([
      1,
      3.4,
      true,
    ]);
    expect(controls.size).toEqual({ x: 100, y: 50 });
    expect(controls.longestSide).toBe(100);
  });

  it('never lets the base go below 1 mm', () => {
    const session = source();
    const controls = new AcrylicControls(session);
    controls.setBaseHeight(0);
    expect(session.settings.baseHeight).toBe(1);
    controls.setBaseHeight(0.4);
    expect(session.settings.baseHeight).toBe(ACRYLIC_LIMITS.baseHeight.min);
    controls.setBaseHeight(2.33);
    expect(session.settings.baseHeight).toBe(2.35);
  });

  it('sets the line height within its range, ignoring what isn’t a number', () => {
    const session = source();
    const controls = new AcrylicControls(session);
    controls.setLineHeight(1.6);
    expect(session.settings.lineHeight).toBe(1.6);
    controls.setLineHeight(Number.NaN);
    expect(session.settings.lineHeight).toBe(1.6);
    controls.setLineHeight(0);
    expect(session.settings.lineHeight).toBe(ACRYLIC_LIMITS.lineHeight.min);
  });

  it('keeps the aspect ratio when a side is set', () => {
    const session = source();
    const controls = new AcrylicControls(session);
    controls.setSize('y', 80);
    expect(controls.size.x).toBeCloseTo(160);
    expect(controls.size.y).toBeCloseTo(80);
  });

  it('switches Fill holes in base and keeps the colour roles', () => {
    const session = source();
    const controls = new AcrylicControls(session);
    controls.setFillBaseHoles(false);
    expect(session.settings.fillBaseHoles).toBe(false);
    expect(session.settings.roles).toBe(roles);
  });

  it('is not ready before an SVG opens', () => {
    const controls = new AcrylicControls({ settings: null, bounds: null, update: () => undefined });
    expect(controls.ready).toBe(false);
  });
});

describe('refusals', () => {
  it('says SVG only, for now, naming the file', () => {
    const text = acrylicRefusal(new File([], 'cat.png', { type: 'image/png' }));
    expect(text).toContain('cat.png');
    expect(text).toContain('SVG only, for now');
  });
});
