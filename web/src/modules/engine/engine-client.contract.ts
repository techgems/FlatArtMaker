import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import type { EngineClient } from './engine-client';
import type { RgbaPixels } from './types';

const [WIDTH, HEIGHT] = [12, 6];

/** Whether a cell of `sampleImage` is transparent. */
function isClear(i: number): boolean {
  return i % WIDTH >= 10 || Math.floor(i / WIDTH) >= 5;
}

/**
 * 12 × 6: a red and a blue 5 × 5 block side by side at the top left, the
 * rest transparent. Blocks this big survive speckle clean-up.
 */
export function sampleImage(): RgbaPixels {
  const data = new Uint8Array(WIDTH * HEIGHT * 4);
  for (let i = 0; i < WIDTH * HEIGHT; i++) {
    if (isClear(i)) continue;
    data.set(i % WIDTH < 5 ? [255, 0, 0, 255] : [0, 0, 255, 255], i * 4);
  }
  return { width: WIDTH, height: HEIGHT, data };
}

/** `sampleImage` as an SVG: the same two blocks in a 12 × 6 view box. */
export function sampleSvg(): Uint8Array {
  return new TextEncoder().encode(
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 6">' +
      '<rect x="0" y="0" width="5" height="5" fill="#ff0000"/>' +
      '<rect x="5" y="0" width="5" height="5" fill="#0000ff"/></svg>',
  );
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

    it('rejects project calls until an image is loaded', async () => {
      await expect(client.previews()).rejects.toThrow();
      await expect(client.mesh()).rejects.toThrow();
      await expect(client.export3mf('prusa', 'x')).rejects.toThrow();
      await expect(client.exportSvg('x')).rejects.toThrow();
      await expect(client.exportStep('x')).rejects.toThrow();
    });

    it('loads an image: its art bounds, and defaults sized to 100 mm', async () => {
      const { bounds, settings } = await client.loadImage(sampleImage());
      expect(bounds).toEqual({ x: 0, y: 0, width: 10, height: 5 });
      expect(settings.scale * Math.max(bounds.width, bounds.height)).toBeCloseTo(100, 9);
    });

    it('loads an SVG: one colour per fill, at 1024 px across, sized to 100 mm', async () => {
      const { bounds, settings } = await client.loadSvg(sampleSvg());
      expect(settings.advanced.outputColours).toBe(2);
      expect([bounds.width, bounds.height]).toEqual([853, 427]);
      expect(settings.scale * Math.max(bounds.width, bounds.height)).toBeCloseTo(100, 9);
      const { mapped } = await client.previews();
      expect([mapped.width, mapped.height]).toEqual([1024, 512]);
      expect(mapped.palette.colours.map((c) => c.display)).toEqual([
        { r: 255, g: 0, b: 0 },
        { r: 0, g: 0, b: 255 },
      ]);
    });

    it('rejects an SVG it can’t print', async () => {
      const text =
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 9 9"><text>Hi</text></svg>';
      await expect(client.loadSvg(new TextEncoder().encode(text))).rejects.toThrow();
    });

    it('rejects pixels that do not match the size', async () => {
      const image = sampleImage();
      await expect(client.loadImage({ ...image, width: 4 })).rejects.toThrow();
    });

    it('previews cover the image, outside cells marked', async () => {
      await client.loadImage(sampleImage());
      const { mapped, vector, report } = await client.previews();
      expect([mapped.width, mapped.height]).toEqual([WIDTH, HEIGHT]);
      expect(mapped.labels).toHaveLength(WIDTH * HEIGHT);
      const ids = new Set(mapped.palette.colours.map((c) => c.id));
      mapped.labels.forEach((label, i) => {
        expect(isClear(i) ? label === mapped.outside : ids.has(label)).toBe(true);
      });
      expect(vector.palette).toEqual(mapped.palette);
      expect(report).toEqual({ thinFeatures: [], droppedEdits: [] });
    });

    it('the colour preview matches the full previews, without tracing', async () => {
      await client.loadImage(sampleImage());
      const { mapped } = await client.previews();
      const colour = await client.colourPreview();
      expect(colour.mapped).toEqual(mapped);
      expect(colour.droppedEdits).toEqual([]);
    });

    it('detected labels cover the image and index the detected colours', async () => {
      await client.loadImage(sampleImage());
      const { mapped } = await client.previews();
      const labels = await client.detectedLabels();
      expect(labels).toHaveLength(WIDTH * HEIGHT);
      const count = mapped.detected.colours.length;
      expect(mapped.mapping.targets).toHaveLength(count);
      labels.forEach((label, i) => {
        expect(isClear(i) ? label === mapped.outside : label < count).toBe(true);
      });
    });

    it('rejects invalid settings and keeps the current ones', async () => {
      const { settings } = await client.loadImage(sampleImage());
      await expect(client.setSettings({ ...settings, colourHeight: 0 })).rejects.toThrow();
      const { vector } = await client.previews();
      expect(vector.extrusion.colour).toBe(settings.colourHeight);
    });

    it('builds a base part of its own only when there is a base height', async () => {
      const { settings } = await client.loadImage(sampleImage());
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
      await client.loadImage(sampleImage());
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

    it('lists edits that cannot apply, and a new image clears the edits', async () => {
      await client.loadImage(sampleImage());
      await client.applyEdits({ ops: [{ op: 'setBase', id: 999 }], position: 1 });
      const { report } = await client.previews();
      expect(report.droppedEdits).toEqual([{ position: 0, reason: 'unknownOutputColour' }]);

      await client.loadImage(sampleImage());
      expect((await client.previews()).report.droppedEdits).toEqual([]);
    });

    it('exports a 3MF package and a named SVG', async () => {
      await client.loadImage(sampleImage());
      const threeMf = await client.export3mf('bambu', 'tiny');
      expect([...threeMf.slice(0, 4)]).toEqual([0x50, 0x4b, 3, 4]);
      const svg = new TextDecoder().decode(await client.exportSvg('tiny'));
      expect(svg).toContain('<title>tiny</title>');
    });

    it('exports a STEP file with the root part named', async () => {
      await client.loadImage(sampleImage());
      const step = new TextDecoder().decode(await client.exportStep('tiny'));
      expect(step.startsWith('ISO-10303-21;')).toBe(true);
      expect(step).toContain("PRODUCT('tiny'");
    });
  });
}
