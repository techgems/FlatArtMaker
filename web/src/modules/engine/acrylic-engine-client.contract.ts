import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import type { AcrylicEngineClient } from './acrylic-engine-client';
import type { AcrylicSettings, ColourInventory } from './types';

/** A 12 × 12 white square inside a closed black frame 2 units wide. */
const FRAME =
  '<rect x="0" y="0" width="12" height="12" fill="#ffffff"/>' +
  '<rect x="0" y="0" width="12" height="2" fill="#000000"/>' +
  '<rect x="0" y="10" width="12" height="2" fill="#000000"/>' +
  '<rect x="0" y="0" width="2" height="12" fill="#000000"/>' +
  '<rect x="10" y="0" width="2" height="12" fill="#000000"/>';

function svg(content: string): Uint8Array {
  return new TextEncoder().encode(
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12">${content}</svg>`,
  );
}

/** Black lines on white: decided without asking. */
export function blackAndWhiteSvg(): Uint8Array {
  return svg(FRAME);
}

/** The frame with a red and a blue block inside: four colours, so the user is asked. */
export function fourColourSvg(): Uint8Array {
  return svg(
    FRAME +
      '<rect x="3" y="3" width="3" height="6" fill="#ff0000"/>' +
      '<rect x="6" y="3" width="3" height="6" fill="#0000ff"/>',
  );
}

/** `settings` with every colour in `inventory` given its suggested role. */
export function withEveryRole(
  settings: AcrylicSettings,
  inventory: ColourInventory,
): AcrylicSettings {
  return {
    ...settings,
    roles: inventory.colours.map(({ colour, suggested }) => ({ colour, role: suggested })),
  };
}

const hex = ({ r, g, b }: { r: number; g: number; b: number }): string =>
  [r, g, b].map((v) => v.toString(16).padStart(2, '0')).join('');

/**
 * What every AcrylicEngineClient must do. Run it against each
 * implementation, so the fake the UI tests use behaves like the real engine.
 */
export function acrylicEngineClientContract(
  name: string,
  create: () => AcrylicEngineClient | Promise<AcrylicEngineClient>,
): void {
  describe(`AcrylicEngineClient contract: ${name}`, () => {
    let client: AcrylicEngineClient;

    beforeEach(async () => {
      client = await create();
    });

    afterEach(() => {
      client.dispose();
    });

    it('reports a version', async () => {
      expect(await client.version()).toMatch(/\S/);
    });

    it('rejects project calls until an SVG is loaded', async () => {
      await expect(client.inventory()).rejects.toThrow();
      await expect(client.detectedLabels()).rejects.toThrow();
      await expect(client.report()).rejects.toThrow();
      await expect(client.mesh()).rejects.toThrow();
      await expect(client.export3mf('prusa', 'x')).rejects.toThrow();
      await expect(client.exportStep('x')).rejects.toThrow();
    });

    it('reads black lines on white as ready, sized to 100 mm, with no roles chosen', async () => {
      const { bounds, settings, inventory } = await client.loadSvg(blackAndWhiteSvg());
      expect(settings.scale * Math.max(bounds.width, bounds.height)).toBeCloseTo(100, 9);
      expect(settings.roles).toEqual([]);
      expect(inventory.verdict).toBe('ready');
      expect(inventory.blackAndWhite).toBe(true);
      const roles = Object.fromEntries(inventory.colours.map((c) => [hex(c.display), c.chosen]));
      expect(roles).toEqual({ '000000': 'lines', ffffff: 'base' });
    });

    it('asks about four colours until every one has a role', async () => {
      const { settings, inventory } = await client.loadSvg(fourColourSvg());
      expect(inventory.verdict).toBe('needsChoice');
      expect(inventory.blackAndWhite).toBe(false);
      expect(inventory.colours).toHaveLength(4);
      await client.setSettings(withEveryRole(settings, inventory));
      expect((await client.inventory()).verdict).toBe('ready');
    });

    it('gives each colour its lightness, and splits suggestions at the brightness cutoff', async () => {
      const { settings, inventory } = await client.loadSvg(fourColourSvg());
      expect(settings.brightnessCutoff).toBe(0.5);
      const lightness = Object.fromEntries(
        inventory.colours.map((c) => [hex(c.display), c.lightness]),
      );
      expect(lightness).toEqual({ '000000': 0, ffffff: 1, ff0000: 0.5, '0000ff': 0.5 });
      const suggested = async (): Promise<Record<string, string>> =>
        Object.fromEntries(
          (await client.inventory()).colours.map((c) => [hex(c.display), c.suggested]),
        );
      expect(await suggested()).toEqual({
        '000000': 'lines',
        ffffff: 'base',
        ff0000: 'base',
        '0000ff': 'base',
      });
      await client.setSettings({ ...settings, brightnessCutoff: 0.6 });
      expect(await suggested()).toEqual({
        '000000': 'lines',
        ffffff: 'base',
        ff0000: 'lines',
        '0000ff': 'lines',
      });
      await expect(client.setSettings({ ...settings, brightnessCutoff: 1.5 })).rejects.toThrow();
    });

    it('rejects an SVG it can’t print', async () => {
      const text =
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 9 9"><text>Hi</text></svg>';
      await expect(client.loadSvg(new TextEncoder().encode(text))).rejects.toThrow();
    });

    it('detected labels cover the art and index the inventory', async () => {
      const { width, height, outside, inventory } = await client.loadSvg(fourColourSvg());
      const labels = await client.detectedLabels();
      expect(labels).toHaveLength(width * height);
      const count = inventory.colours.length;
      expect(labels.every((label) => label === outside || label < count)).toBe(true);
    });

    it('rejects a base below 1 mm and keeps the current settings', async () => {
      const { settings } = await client.loadSvg(blackAndWhiteSvg());
      await expect(client.setSettings({ ...settings, baseHeight: 0 })).rejects.toThrow();
      await expect(client.setSettings({ ...settings, baseHeight: 0.5 })).rejects.toThrow();
      const report = await client.report();
      expect(Math.max(report.widthMm, report.heightMm)).toBeCloseTo(100, 6);
    });

    it('builds a Base and a Lines part, with no colour warning for black and white', async () => {
      await client.loadSvg(blackAndWhiteSvg());
      const report = await client.report();
      expect(report.parts.map((p) => [p.kind, p.name, p.slot])).toEqual([
        ['base', 'Base', 1],
        ['colour', 'Lines', 2],
      ]);
      expect(report.colourWarning).toBe(false);
      expect(report.inventory.verdict).toBe('ready');
    });

    it('warns about colours once they are read as lines or base', async () => {
      const { settings, inventory } = await client.loadSvg(fourColourSvg());
      await client.setSettings(withEveryRole(settings, inventory));
      expect((await client.report()).colourWarning).toBe(true);
    });

    it('gives mesh buffers that index their own vertices', async () => {
      await client.loadSvg(blackAndWhiteSvg());
      const { parts } = await client.mesh();
      expect(parts.map((p) => p.name)).toEqual(['Base', 'Lines']);
      for (const part of parts) {
        expect(part.positions.length % 3).toBe(0);
        expect(part.indices.length % 3).toBe(0);
        expect(part.indices.length).toBeGreaterThan(0);
        const vertices = part.positions.length / 3;
        expect(part.indices.every((v) => v < vertices)).toBe(true);
      }
    });

    it('exports a 3MF package and a STEP file with the root part named', async () => {
      await client.loadSvg(blackAndWhiteSvg());
      const threeMf = await client.export3mf('bambu', 'tiny');
      expect([...threeMf.slice(0, 4)]).toEqual([0x50, 0x4b, 3, 4]);
      const step = new TextDecoder().decode(await client.exportStep('tiny'));
      expect(step.startsWith('ISO-10303-21;')).toBe(true);
      expect(step).toContain("PRODUCT('tiny'");
    });

    it('a new SVG starts over, with no roles', async () => {
      const { settings, inventory } = await client.loadSvg(fourColourSvg());
      await client.setSettings(withEveryRole(settings, inventory));
      const again = await client.loadSvg(fourColourSvg());
      expect(again.settings.roles).toEqual([]);
      expect(again.inventory.verdict).toBe('needsChoice');
    });
  });
}
