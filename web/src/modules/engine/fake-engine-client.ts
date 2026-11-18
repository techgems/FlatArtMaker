import type { EngineClient } from './engine-client';
import type {
  ArtBounds,
  ColourPreview,
  DetectedPalette,
  DroppedEdit,
  EditLog,
  EditOp,
  LoadedImageInfo,
  MappedPreview,
  MeshBuffers,
  MeshPartBuffers,
  OutputColour,
  OutputPalette,
  Previews,
  RgbaPixels,
  Settings,
  SimilarityTree,
} from './types';

const OUTSIDE = 0xffff;
const ALPHA_THRESHOLD = 128;

interface Project {
  readonly width: number;
  readonly height: number;
  readonly labels: Uint16Array;
  readonly palette: OutputPalette;
  readonly bounds: ArtBounds;
  settings: Settings;
  edits: EditLog;
}

function defaultSettings(bounds: ArtBounds): Settings {
  return {
    version: 1,
    colourHeight: 1,
    baseHeight: 3.4,
    scale: 100 / Math.max(bounds.width, bounds.height),
    minFeature: 0.25,
    load: { alphaThreshold: ALPHA_THRESHOLD, background: undefined },
    advanced: {
      detectedColours: 24,
      outputColours: 8,
      speckleArea: 16,
      traceUpscale: 2,
      smoothing: 0.5,
      corner: 60,
      curveTolerance: 0.02,
      fillBaseHoles: true,
    },
  };
}

/** Each distinct opaque colour becomes an output colour; the rest is outside. */
function analyse(pixels: RgbaPixels): Omit<Project, 'settings' | 'edits'> {
  const { width, height, data } = pixels;
  if (data.length !== width * height * 4) throw new Error('The pixels do not match the size');
  const colours: OutputColour[] = [];
  const labels = new Uint16Array(width * height).fill(OUTSIDE);
  let [minX, minY, maxX, maxY] = [width, height, -1, -1];
  for (let i = 0; i < width * height; i++) {
    const [r = 0, g = 0, b = 0, a = 0] = data.subarray(i * 4, i * 4 + 4);
    if (a < ALPHA_THRESHOLD) continue;
    let colour = colours.find((c) => c.display.r === r && c.display.g === g && c.display.b === b);
    if (colour === undefined) {
      colour = { id: colours.length, name: `Colour${colours.length + 1}`, display: { r, g, b } };
      colours.push(colour);
    }
    labels[i] = colour.id;
    const [x, y] = [i % width, Math.floor(i / width)];
    [minX, minY, maxX, maxY] = [
      Math.min(minX, x),
      Math.min(minY, y),
      Math.max(maxX, x),
      Math.max(maxY, y),
    ];
  }
  if (maxX < 0) throw new Error('The image has nothing opaque');
  const bounds = { x: minX, y: minY, width: maxX - minX + 1, height: maxY - minY + 1 };
  return { width, height, labels, bounds, palette: { colours, base: colours[0]?.id } };
}

/** The longest side an SVG is rasterised to, as in the real engine. */
const SVG_SIDE = 1024;

/**
 * A tiny SVG reader for tests: the view box, and `<rect>`s with a hex
 * `fill`, drawn in order. Text is refused, as the real engine refuses it.
 */
function rasterizeSvg(svg: Uint8Array): RgbaPixels {
  const text = new TextDecoder().decode(svg);
  if (/<text[\s>]/.test(text)) throw new Error('This SVG uses text, which can’t be printed.');
  const box = /viewBox="([^"]*)"/
    .exec(text)?.[1]
    ?.trim()
    .split(/[\s,]+/)
    .map(Number);
  const [vw = NaN, vh = NaN] = box?.slice(2) ?? [];
  if (!(vw > 0 && vh > 0)) throw new Error('This file couldn’t be read as an SVG');
  const k = SVG_SIDE / Math.max(vw, vh);
  const [width, height] = [Math.ceil(vw * k), Math.ceil(vh * k)];
  const data = new Uint8Array(width * height * 4);
  for (const [, attributes = ''] of text.matchAll(/<rect\b([^>]*)>/g)) {
    const attr = (name: string): string | undefined =>
      new RegExp(`\\b${name}="([^"]*)"`).exec(attributes)?.[1];
    const fill = attr('fill') ?? '#000000';
    if (!/^#[0-9a-f]{6}$/i.test(fill)) continue;
    const rgba = [1, 3, 5].map((i) => parseInt(fill.slice(i, i + 2), 16)).concat(255);
    const at = (name: string): number => Number(attr(name) ?? 0) * k;
    const [x, y] = [at('x'), at('y')];
    const [x0, y0] = [Math.round(x), Math.round(y)];
    const [x1, y1] = [Math.round(x + at('width')), Math.round(y + at('height'))];
    for (let py = Math.max(0, y0); py < Math.min(height, y1); py++) {
      for (let px = Math.max(0, x0); px < Math.min(width, x1); px++) {
        data.set(rgba, (py * width + px) * 4);
      }
    }
  }
  return { width, height, data };
}

function mappedPreview(p: Project): MappedPreview {
  const { width, height, palette } = p;
  return {
    width,
    height,
    outside: OUTSIDE,
    palette,
    detected: detected(p),
    // Detected colour i is output colour i: ids are 0..n in the fake.
    mapping: { targets: palette.colours.map((c) => c.id) },
    similarity: similarity(palette.colours.length),
    labels: p.labels.slice(),
  };
}

/** One detected colour per output colour, at a rough OKLab for its RGB. */
function detected(project: Project): DetectedPalette {
  const counts = new Map<number, number>();
  for (const label of project.labels) counts.set(label, (counts.get(label) ?? 0) + 1);
  return {
    colours: project.palette.colours.map(({ id, display: { r, g, b } }) => ({
      colour: { l: (r + g + b) / 765, a: (r - g) / 510, b: (g - b) / 510 },
      pixels: counts.get(id) ?? 0,
    })),
  };
}

/** Merges in label order: 0 with 1, then that group with 2, and so on. */
function similarity(colours: number): SimilarityTree {
  const merges = Array.from({ length: Math.max(0, colours - 1) }, (_, i) => ({
    joined: [i === 0 ? 0 : colours + i - 1, i + 1] as [number, number],
    distance: i + 1,
  }));
  return { colours, edgeTones: 0, merges };
}

/** The output colour an operation names, for those that must name an existing one. */
function namedColour(op: EditOp): number | undefined {
  switch (op.op) {
    case 'map':
      return op.output;
    case 'changeOutputColour':
    case 'deleteOutput':
    case 'rename':
    case 'setBase':
      return op.id;
    case 'paintRegion':
      return op.colour;
    case 'addOutput':
    case 'reorder':
    case 'pinDetected':
    case 'resetMapping':
      return undefined;
    default: {
      const unknown: never = op;
      return unknown;
    }
  }
}

function droppedEdits(project: Project): DroppedEdit[] {
  const ids = new Set(project.palette.colours.map((c) => c.id));
  return project.edits.ops.slice(0, project.edits.position).flatMap((op, position) => {
    const named = namedColour(op);
    return named === undefined || ids.has(named)
      ? []
      : [{ position, reason: 'unknownOutputColour' as const }];
  });
}

/** One triangle per part: enough to exercise the buffers. */
function part(project: Project, colour: OutputColour, kind: 'base' | 'colour'): MeshPartBuffers {
  const slot = project.palette.colours.indexOf(colour) + 1;
  return {
    kind,
    colour: colour.id,
    name: kind === 'base' ? 'Base' : colour.name,
    display: colour.display,
    slot,
    positions: new Float32Array([0, 0, 0, 1, 0, 0, 0, 1, 0]),
    indices: new Uint32Array([0, 1, 2]),
  };
}

/** Runs `fn` as a promise, so a throw becomes a rejection, as in the real client. */
function attempt<T>(fn: () => T): Promise<T> {
  return new Promise((resolve) => resolve(fn()));
}

function checkSettings(settings: Settings): void {
  const height = settings.colourHeight;
  if (!(height > 0 && height <= 10)) throw new Error(`Invalid layer height: ${height}`);
  if (!(settings.scale > 0)) throw new Error(`Invalid print scale: ${settings.scale}`);
}

/**
 * An in-memory EngineClient for tests. It follows the client contract with
 * canned geometry: every distinct opaque colour is an output colour, and
 * meshes and files are placeholders.
 */
export function createFakeEngineClient(): EngineClient {
  let project: Project | null = null;

  function open(): Project {
    if (project === null) throw new Error('No image is loaded');
    return project;
  }

  return {
    version: () => Promise.resolve('0.0.0-fake'),

    loadImage: (pixels): Promise<LoadedImageInfo> =>
      attempt(() => {
        const loaded = analyse(pixels);
        const settings = defaultSettings(loaded.bounds);
        project = { ...loaded, settings, edits: { ops: [], position: 0 } };
        return { bounds: loaded.bounds, settings };
      }),

    loadSvg: (svg): Promise<LoadedImageInfo> =>
      attempt(() => {
        const loaded = analyse(rasterizeSvg(svg));
        const defaults = defaultSettings(loaded.bounds);
        const fills = Math.min(Math.max(loaded.palette.colours.length, 1), 16);
        const settings = { ...defaults, advanced: { ...defaults.advanced, outputColours: fills } };
        project = { ...loaded, settings, edits: { ops: [], position: 0 } };
        return { bounds: loaded.bounds, settings };
      }),

    setSettings: (settings) =>
      attempt(() => {
        checkSettings(settings);
        open().settings = settings;
      }),

    applyEdits: (log) =>
      attempt(() => {
        open().edits = log;
      }),

    previews: (): Promise<Previews> =>
      attempt(() => {
        const p = open();
        const { width, height, palette, settings } = p;
        return {
          mapped: mappedPreview(p),
          vector: {
            borders: { width, height, junctions: [], borders: [], faces: [] },
            palette,
            scale: settings.scale,
            extrusion: {
              colour: settings.colourHeight,
              base: settings.baseHeight,
              fillBaseHoles: settings.advanced.fillBaseHoles,
            },
          },
          report: { thinFeatures: [], droppedEdits: droppedEdits(p) },
        };
      }),

    colourPreview: (): Promise<ColourPreview> =>
      attempt(() => {
        const p = open();
        return { mapped: mappedPreview(p), droppedEdits: droppedEdits(p) };
      }),

    detectedLabels: () => attempt(() => open().labels.slice()),

    mesh: (): Promise<MeshBuffers> =>
      attempt(() => {
        const p = open();
        const base = p.palette.colours.find((c) => c.id === p.palette.base);
        if (p.settings.baseHeight === undefined || base === undefined) {
          return { parts: p.palette.colours.map((c) => part(p, c, 'colour')) };
        }
        // The base colour prints as part of the base.
        const others = p.palette.colours.filter((c) => c !== base);
        return { parts: [part(p, base, 'base'), ...others.map((c) => part(p, c, 'colour'))] };
      }),

    export3mf: (slicer, name) =>
      attempt(() => {
        open();
        return new TextEncoder().encode(`PK\u0003\u0004${slicer}:${name}`);
      }),

    exportSvg: (name) =>
      attempt(() => {
        open();
        return new TextEncoder().encode(`<svg><title>${name}</title></svg>`);
      }),

    exportStep: (name) =>
      attempt(() => {
        open();
        return new TextEncoder().encode(
          `ISO-10303-21;\nDATA;\n#1 = PRODUCT('${name}', '${name}', '', ());\nENDSEC;\nEND-ISO-10303-21;\n`,
        );
      }),

    dispose: () => {
      project = null;
    },
  };
}
