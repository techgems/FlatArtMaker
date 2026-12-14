import { describe, expect, it } from 'vitest';
import type { AcrylicSettings, ColourInventory, InventoryColour, Role } from '../engine';
import { PreScreen } from './pre-screen.svelte';
import { highlightOf, paintRoles } from './utils/paint-roles';
import { routeAfterOpen } from './utils/route';

/** A grey of HSL `lightness`, covering `share` of the art, with the engine's `chosen` role. */
function grey(lightness: number, share: number, chosen?: Role): InventoryColour {
  const v = Math.round(lightness * 255);
  const suggested: Role = lightness < 0.5 ? 'lines' : 'base';
  return {
    colour: { l: lightness, a: 0, b: 0 },
    display: { r: v, g: v, b: v },
    share,
    lightness,
    suggested,
    chosen: chosen ?? suggested,
  };
}

function inventory(
  colours: InventoryColour[],
  verdict: ColourInventory['verdict'] = 'needsChoice',
  blackAndWhite = false,
): ColourInventory {
  return { colours, verdict, blackAndWhite };
}

/** Dark grey, mid grey, light grey; the light one covers most. */
const three = (): ColourInventory => inventory([grey(0.2, 0.2), grey(0.45, 0.1), grey(0.9, 0.7)]);

const settings: AcrylicSettings = {
  version: 1,
  lineHeight: 1,
  baseHeight: 1,
  scale: 0.2,
  fillBaseHoles: true,
  curveTolerance: 0.02,
  roles: [],
  brightnessCutoff: 0.5,
};

describe('PreScreen', () => {
  it('presets every colour by the slider, and lists the largest first', () => {
    const screen = new PreScreen(three(), 0.5);
    expect(screen.roles).toEqual(['lines', 'lines', 'base']);
    expect(screen.rows.map((r) => r.label)).toEqual([2, 0, 1]);
    expect(screen.rows.every((r) => r.suggested)).toBe(true);
  });

  it('moving the slider sets every colour again, including ones the user set', () => {
    const screen = new PreScreen(three(), 0.5);
    screen.setRole(2, 'lines');
    expect(screen.roleOf(2)).toBe('lines');
    screen.setCutoff(0.3);
    expect(screen.cutoff).toBe(0.3);
    expect(screen.roles).toEqual(['lines', 'base', 'base']);
    screen.setCutoff(0.95);
    expect(screen.roles).toEqual(['lines', 'lines', 'lines']);
  });

  it('keeps the slider in range and on its 0.01 steps, ignoring what isn’t a number', () => {
    const screen = new PreScreen(three(), 0.5);
    screen.setCutoff(1.7);
    expect(screen.cutoff).toBe(1);
    screen.setCutoff(0.123);
    expect(screen.cutoff).toBe(0.12);
    screen.setCutoff(Number.NaN);
    expect(screen.cutoff).toBe(0.12);
  });

  it('a row switch changes one colour and marks it as the user’s', () => {
    const screen = new PreScreen(three(), 0.5);
    screen.setRole(1, 'base');
    expect(screen.roles).toEqual(['lines', 'base', 'base']);
    expect(screen.rows.find((r) => r.label === 1)?.suggested).toBe(false);
    screen.setRole(1, 'lines');
    expect(screen.rows.find((r) => r.label === 1)?.suggested).toBe(true);
  });

  it('blocks Continue, saying why, while no colour is lines', () => {
    const screen = new PreScreen(three(), 0.5);
    expect(screen.blocked).toBeNull();
    screen.setCutoff(0);
    expect(screen.linesCount).toBe(0);
    expect(screen.blocked).toMatch(/at least one colour as Lines/);
    screen.setRole(2, 'lines');
    expect(screen.blocked).toBeNull();
  });

  it('Continue sends the slider and a role for every colour', () => {
    const screen = new PreScreen(three(), 0.5);
    screen.setCutoff(0.3);
    screen.setRole(2, 'lines');
    const applied = screen.apply(settings);
    expect(applied.brightnessCutoff).toBe(0.3);
    expect(applied.roles.map((r) => r.role)).toEqual(['lines', 'base', 'lines']);
    expect(applied.roles.map((r) => r.colour.l)).toEqual([0.2, 0.45, 0.9]);
    expect(applied.lineHeight).toBe(settings.lineHeight);
  });

  it('reopens with saved roles: only those that differ from the slider are the user’s', () => {
    const saved = inventory(
      [grey(0.2, 0.2, 'lines'), grey(0.45, 0.1, 'base'), grey(0.9, 0.7, 'base')],
      'ready',
    );
    const screen = new PreScreen(saved, 0.5);
    expect(screen.roles).toEqual(['lines', 'base', 'base']);
    expect(screen.rows.map((r) => [r.label, r.suggested])).toEqual([
      [2, true],
      [0, true],
      [1, false],
    ]);
  });

  it('loads the label map, or says why it couldn’t', async () => {
    const screen = new PreScreen(three(), 0.5);
    await screen.load({ detectedLabels: () => Promise.resolve(new Uint16Array([0, 1])) });
    expect([...(screen.labels ?? [])]).toEqual([0, 1]);
    const failed = new PreScreen(three(), 0.5);
    await failed.load({ detectedLabels: () => Promise.reject(new Error('gone')) });
    expect(failed.error).toBe('gone');
  });
});

describe('paintRoles', () => {
  it('draws lines black, base white, outside clear and the highlight in its own colour', () => {
    const outside = 9;
    const labels = new Uint16Array([0, 1, outside, 1]);
    const out = new Uint8ClampedArray(labels.length * 4);
    paintRoles(labels, outside, ['lines', 'base'], highlightOf(1, { r: 211, g: 91, b: 65 }), out);
    expect([...out.subarray(0, 4)]).toEqual([0, 0, 0, 255]);
    expect([...out.subarray(4, 8)]).toEqual([211, 91, 65, 255]);
    expect(out[11]).toBe(0);
    paintRoles(labels, outside, ['lines', 'base'], null, out);
    expect([...out.subarray(12, 16)]).toEqual([255, 255, 255, 255]);
  });

  it('highlights black in cyan, which shows on the black lines', () => {
    expect(highlightOf(0, { r: 0, g: 0, b: 0 }).rgb).toEqual([34, 211, 238]);
    expect(highlightOf(2, { r: 1, g: 0, b: 0 }).rgb).toEqual([1, 0, 0]);
  });
});

describe('routeAfterOpen', () => {
  it('sends black and white to the model, with no warning', () => {
    const bw = inventory([grey(0, 0.3), grey(1, 0.7)], 'ready', true);
    expect(routeAfterOpen(bw)).toEqual({ to: 'model', colourWarning: false });
  });

  it('sends two decided colours to the model, with the warning', () => {
    const two = inventory([grey(0.2, 0.3), grey(0.9, 0.7)], 'ready');
    expect(routeAfterOpen(two)).toEqual({ to: 'model', colourWarning: true });
  });

  it('opens the pre-screen when the colours need a choice', () => {
    expect(routeAfterOpen(three())).toEqual({ to: 'preScreen', colourWarning: true });
  });
});
