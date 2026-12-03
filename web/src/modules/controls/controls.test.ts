import { describe, expect, it } from 'vitest';
import type { ArtBounds, ColourPreview, Settings } from '../engine';
import { Controls, type SettingsSource } from './controls.svelte';
import { fit } from './utils/clamp';
import { LIMITS } from './utils/limits';
import { scaleFor } from './utils/size';

/** Art 400 × 300 px, at 100 mm on its longest side. */
const bounds: ArtBounds = { x: 0, y: 0, width: 400, height: 300 };

function defaults(): Settings {
  return {
    version: 2,
    colourHeight: 1,
    baseHeight: 3.4,
    scale: 100 / 400,
    advanced: { outputColours: undefined, curveTolerance: 0.02, fillBaseHoles: true },
  };
}

/** A colour mapping with `count` detected colours; only their number matters here. */
function colours(count: number): ColourPreview {
  const detected = Array.from({ length: count }, () => ({
    colour: { l: 0, a: 0, b: 0 },
    pixels: 1,
  }));
  return {
    mapped: {
      width: 1,
      height: 1,
      outside: 0xffff,
      labels: new Uint16Array(1),
      palette: { colours: [], base: undefined },
      detected: { colours: detected },
      mapping: { targets: [] },
      similarity: { colours: count, merges: [] },
    },
    droppedEdits: [],
  };
}

/** A source that keeps whatever the controls send it, with 5 detected colours. */
function source(): SettingsSource & { settings: Settings; colours: ColourPreview | null } {
  return {
    settings: defaults(),
    bounds,
    colours: colours(5),
    update(settings) {
      this.settings = settings;
    },
  };
}

describe('X/Y size', () => {
  it('sets Y from the aspect ratio when X is typed', () => {
    const s = source();
    const controls = new Controls(s);
    controls.setSize('x', 200);
    expect(controls.size.x).toBeCloseTo(200, 10);
    expect(controls.size.y).toBeCloseTo(150, 10);
  });

  it('sets X from the aspect ratio when Y is typed', () => {
    const controls = new Controls(source());
    controls.setSize('y', 60);
    expect(controls.size.x).toBeCloseTo(80, 10);
  });

  it('keeps the longest side within 20–300 mm', () => {
    expect((scaleFor('x', 1000, bounds) ?? 0) * 400).toBeCloseTo(300, 10);
    expect((scaleFor('y', 1, bounds) ?? 0) * 400).toBeCloseTo(20, 10);
    expect(scaleFor('x', Number.NaN, bounds)).toBeNull();
  });
});

describe('slider limits', () => {
  it('never lets C be 0', () => {
    const s = source();
    const controls = new Controls(s);
    controls.setColourHeight(0);
    expect(s.settings.colourHeight).toBe(LIMITS.colourHeight.min);
    controls.setColourHeight(-3);
    expect(s.settings.colourHeight).toBe(0.1);
  });

  it('snaps to the step and ignores what isn’t a number', () => {
    expect(fit(0.33, LIMITS.colourHeight)).toBe(0.35);
    expect(fit(Number.NaN, LIMITS.colourHeight)).toBeNull();
    expect(fit(0.0049, LIMITS.curveTolerance)).toBe(0.005);
  });
});

describe('base height', () => {
  it('B = 0 means no base and disables the base-only controls', () => {
    const s = source();
    const controls = new Controls(s);
    expect(controls.noBase).toBe(false);
    controls.setBaseHeight(0);
    expect(s.settings.baseHeight).toBeUndefined();
    expect(controls.noBase).toBe(true);
    controls.setBaseHeight(2);
    expect(s.settings.baseHeight).toBe(2);
    expect(controls.noBase).toBe(false);
  });
});

describe('output colours', () => {
  it('defaults to the detected colours, with no count set', () => {
    const s = source();
    const controls = new Controls(s);
    expect(controls.outputColours).toBe(5);
    expect(controls.outputColoursLimit).toEqual({ min: 1, max: 5, step: 1 });
  });

  it('runs from 1 to the detected colours, and is unset again at the top', () => {
    const s = source();
    const controls = new Controls(s);
    controls.setOutputColours(0);
    expect(s.settings.advanced.outputColours).toBe(1);
    controls.setOutputColours(3.4);
    expect(s.settings.advanced.outputColours).toBe(3);
    expect(controls.outputColours).toBe(3);
    controls.setOutputColours(40);
    expect(s.settings.advanced.outputColours).toBeUndefined();
    expect(controls.outputColours).toBe(5);
  });

  it('waits for the detected colours before taking a count', () => {
    const s = { ...source(), colours: null };
    const controls = new Controls(s);
    expect(controls.detectedCount).toBeNull();
    controls.setOutputColours(2);
    expect(s.settings.advanced.outputColours).toBeUndefined();
  });

  it('shows a saved count above the detected colours as the detected colours', () => {
    const s = source();
    s.settings = { ...s.settings, advanced: { ...s.settings.advanced, outputColours: 12 } };
    expect(new Controls(s).outputColours).toBe(5);
  });
});

describe('curve tolerance', () => {
  it('keeps to its range', () => {
    const s = source();
    const controls = new Controls(s);
    controls.setCurveTolerance(1);
    expect(s.settings.advanced.curveTolerance).toBe(LIMITS.curveTolerance.max);
    expect(controls.curveTolerance).toBe(0.2);
  });
});
