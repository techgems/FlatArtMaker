import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import type { EngineClient } from './engine-client';
import type { MappedPreview } from './types';

/** The sample's view box: 12 × 6 units. */
const VIEW_WIDTH = 12;

/**
 * A red and a blue 5 × 5 block side by side at the top left of a 12 × 6
 * view box, the rest empty.
 */
export function sampleSvg(): Uint8Array {
  return new TextEncoder().encode(
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 6">' +
      '<rect x="0" y="0" width="5" height="5" fill="#ff0000"/>' +
      '<rect x="5" y="0" width="5" height="5" fill="#0000ff"/></svg>',
  );
}

/** The label-map cell under view-box point (`x`, `y`). */
function labelAt(mapped: MappedPreview, labels: Uint16Array, x: number, y: number): number {
  const k = mapped.width / VIEW_WIDTH;
  return labels[Math.floor(y * k) * mapped.width + Math.floor(x * k)] ?? -1;
}

/**
 * What every EngineClient must do. Run it against each implementation, so
 * the fake the UI tests use behaves like the real engine.
 */
export function engineClientContract(
  name: string,
  create: () => EngineClient | Promise<EngineClient>,
): void {
  describe(`EngineClient contract: ${name}`, () => {
    let client: EngineClient;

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
      await expect(client.previews()).rejects.toThrow();
      await expect(client.mesh()).rejects.toThrow();
      await expect(client.export3mf('prusa', 'x')).rejects.toThrow();
      await expect(client.exportSvg('x')).rejects.toThrow();
      await expect(client.exportStep('x')).rejects.toThrow();
    });

    it('loads an SVG: one colour per fill, at 1024 px across, sized to 100 mm', async () => {
      const { bounds, settings } = await client.loadSvg(sampleSvg());
      expect([bounds.width, bounds.height]).toEqual([853, 427]);
      expect(settings.scale * Math.max(bounds.width, bounds.height)).toBeCloseTo(100, 9);
      const { mapped } = await client.previews();
      expect([mapped.width, mapped.height]).toEqual([1024, 512]);
      expect(mapped.palette.colours.map((c) => c.display)).toEqual([
        { r: 255, g: 0, b: 0 },
        { r: 0, g: 0, b: 255 },
      ]);
    });

    it('sets no colour count on a new project', async () => {
      const { settings } = await client.loadSvg(sampleSvg());
      expect(settings.advanced.outputColours).toBeUndefined();
    });

    it('rejects an SVG it can’t print', async () => {
      const text =
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 9 9"><text>Hi</text></svg>';
      await expect(client.loadSvg(new TextEncoder().encode(text))).rejects.toThrow();
    });

    it('previews cover the art, outside cells marked', async () => {
      await client.loadSvg(sampleSvg());
      const { mapped, vector, report } = await client.previews();
      expect(mapped.labels).toHaveLength(mapped.width * mapped.height);
      const [red, blue] = mapped.palette.colours.map((c) => c.id);
      expect(labelAt(mapped, mapped.labels, 2.5, 2.5)).toBe(red);
      expect(labelAt(mapped, mapped.labels, 7.5, 2.5)).toBe(blue);
      expect(labelAt(mapped, mapped.labels, 11, 5.5)).toBe(mapped.outside);
      const ids = new Set(mapped.palette.colours.map((c) => c.id));
      expect(mapped.labels.every((label) => label === mapped.outside || ids.has(label))).toBe(true);
      expect(vector.palette).toEqual(mapped.palette);
      expect(report).toEqual({ droppedEdits: [] });
    });

    it('the colour preview matches the full previews', async () => {
      await client.loadSvg(sampleSvg());
      const { mapped } = await client.previews();
      const colour = await client.colourPreview();
      expect(colour.mapped).toEqual(mapped);
      expect(colour.droppedEdits).toEqual([]);
    });

    it('detected labels cover the art and index the detected colours', async () => {
      await client.loadSvg(sampleSvg());
      const { mapped } = await client.previews();
      const labels = await client.detectedLabels();
      expect(labels).toHaveLength(mapped.width * mapped.height);
      const count = mapped.detected.colours.length;
      expect(mapped.mapping.targets).toHaveLength(count);
      expect(labelAt(mapped, labels, 2.5, 2.5)).toBeLessThan(count);
      expect(labelAt(mapped, labels, 11, 5.5)).toBe(mapped.outside);
      expect(labels.every((label) => label === mapped.outside || label < count)).toBe(true);
    });

    it('rejects invalid settings and keeps the current ones', async () => {
      const { settings } = await client.loadSvg(sampleSvg());
      await expect(client.setSettings({ ...settings, colourHeight: 0 })).rejects.toThrow();
      const { vector } = await client.previews();
      expect(vector.extrusion.colour).toBe(settings.colourHeight);
    });

    it('builds a base part of its own only when there is a base height', async () => {
      const { settings } = await client.loadSvg(sampleSvg());
      const withBase = await client.mesh();
      expect(withBase.parts.map((p) => p.kind)).toEqual(['base', 'colour', 'colour']);
      const [base, ...colours] = withBase.parts;
      expect(base?.name).toBe('Base');
      expect(colours.map((p) => p.slot)).toContain(base?.slot);

      await client.setSettings({ ...settings, baseHeight: undefined });
      const flat = await client.mesh();
      expect(flat.parts.map((p) => p.kind)).toEqual(['colour', 'colour']);
    });

    it('gives mesh buffers that index their own vertices, slots without gaps', async () => {
      await client.loadSvg(sampleSvg());
      const { parts } = await client.mesh();
      for (const part of parts) {
        expect(part.positions.length % 3).toBe(0);
        expect(part.indices.length % 3).toBe(0);
        expect(part.indices.length).toBeGreaterThan(0);
        const vertices = part.positions.length / 3;
        expect(part.indices.every((v) => v < vertices)).toBe(true);
      }
      const slots = parts.map((p) => p.slot ?? 0).sort((a, b) => a - b);
      // The base shares its colour's slot.
      expect(slots).toEqual([1, 1, 2]);
    });

    it('lists edits that cannot apply, and a new SVG clears the edits', async () => {
      await client.loadSvg(sampleSvg());
      await client.applyEdits({ ops: [{ op: 'setBase', id: 999 }], position: 1 });
      const { report } = await client.previews();
      expect(report.droppedEdits).toEqual([{ position: 0, reason: 'unknownOutputColour' }]);

      await client.loadSvg(sampleSvg());
      expect((await client.previews()).report.droppedEdits).toEqual([]);
    });

    it('exports a 3MF package and a named SVG', async () => {
      await client.loadSvg(sampleSvg());
      const threeMf = await client.export3mf('bambu', 'tiny');
      expect([...threeMf.slice(0, 4)]).toEqual([0x50, 0x4b, 3, 4]);
      const svg = new TextDecoder().decode(await client.exportSvg('tiny'));
      expect(svg).toContain('<title>tiny</title>');
    });

    it('exports a STEP file with the root part named', async () => {
      await client.loadSvg(sampleSvg());
      const step = new TextDecoder().decode(await client.exportStep('tiny'));
      expect(step.startsWith('ISO-10303-21;')).toBe(true);
      expect(step).toContain("PRODUCT('tiny'");
    });
  });
}
