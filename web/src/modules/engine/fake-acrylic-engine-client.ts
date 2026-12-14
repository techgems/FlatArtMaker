import type { AcrylicEngineClient } from './acrylic-engine-client';
import type {
  AcrylicReport,
  AcrylicSettings,
  ArtBounds,
  ColourInventory,
  InventoryColour,
  LoadedAcrylicSvg,
  MeshBuffers,
  MeshPartBuffers,
  MeshPartInfo,
  Rgb,
  Role,
  Verdict,
} from './types';
import { attempt, rasterizeSvg } from './utils/fake-svg';

const OUTSIDE = 0xffff;
const BLACK: Rgb = { r: 0, g: 0, b: 0 };
const WHITE: Rgb = { r: 255, g: 255, b: 255 };

interface Project {
  readonly width: number;
  readonly height: number;
  /** An index into `colours`, or `OUTSIDE`. */
  readonly labels: Uint16Array;
  /** The distinct fills, in the order they first appear. */
  readonly colours: readonly Rgb[];
  readonly pixels: readonly number[];
  readonly bounds: ArtBounds;
  settings: AcrylicSettings;
}

function defaultSettings(bounds: ArtBounds): AcrylicSettings {
  return {
    version: 1,
    lineHeight: 1,
    baseHeight: 3.4,
    scale: 100 / Math.max(bounds.width, bounds.height),
    fillBaseHoles: true,
    curveTolerance: 0.02,
    roles: [],
    brightnessCutoff: 0.5,
  };
}

/** Each distinct painted colour is a detected colour; the rest is outside. */
function analyse(svg: Uint8Array): Omit<Project, 'settings'> {
  const { width, height, data } = rasterizeSvg(svg);
  const colours: Rgb[] = [];
  const pixels: number[] = [];
  const labels = new Uint16Array(width * height).fill(OUTSIDE);
  let [minX, minY, maxX, maxY] = [width, height, -1, -1];
  for (let i = 0; i < width * height; i++) {
    const [r = 0, g = 0, b = 0, a = 0] = data.subarray(i * 4, i * 4 + 4);
    if (a === 0) continue;
    let label = colours.findIndex((c) => c.r === r && c.g === g && c.b === b);
    if (label < 0) {
      label = colours.push({ r, g, b }) - 1;
      pixels.push(0);
    }
    labels[i] = label;
    pixels[label] = (pixels[label] ?? 0) + 1;
    const [x, y] = [i % width, Math.floor(i / width)];
    [minX, minY, maxX, maxY] = [
      Math.min(minX, x),
      Math.min(minY, y),
      Math.max(maxX, x),
      Math.max(maxY, y),
    ];
  }
  if (maxX < 0) throw new Error('The SVG has nothing visible to print');
  const bounds = { x: minX, y: minY, width: maxX - minX + 1, height: maxY - minY + 1 };
  return { width, height, labels, colours, pixels, bounds };
}

/** A rough OKLab for an sRGB colour: enough to be a stable ID in the fake. */
function oklab({ r, g, b }: Rgb): InventoryColour['colour'] {
  return { l: (r + g + b) / 765, a: (r - g) / 510, b: (g - b) / 510 };
}

function hslLightness({ r, g, b }: Rgb): number {
  return (Math.max(r, g, b) + Math.min(r, g, b)) / 510;
}

const sameRgb = (x: Rgb, y: Rgb): boolean => x.r === y.r && x.g === y.g && x.b === y.b;

/** The engine's rule (`specs/acrylic-flat-to-paint.md`, "Colours"). */
function inventory(project: Project): ColourInventory {
  const { colours, pixels, settings } = project;
  const lightness = colours.map(hslLightness);
  const [first = 0, second = 0] = lightness;
  const byDarkness: readonly Role[] | null =
    colours.length === 2 && first !== second
      ? first < second
        ? ['lines', 'base']
        : ['base', 'lines']
      : null;
  const total = pixels.reduce((sum, n) => sum + n, 0);
  const chosen = (colour: InventoryColour['colour']): Role | undefined =>
    settings.roles.find(
      (c) => c.colour.l === colour.l && c.colour.a === colour.a && c.colour.b === colour.b,
    )?.role;
  const entries = colours.map((display, i): InventoryColour => {
    const light = lightness[i] ?? 0;
    const suggested = byDarkness?.[i] ?? (light < settings.brightnessCutoff ? 'lines' : 'base');
    const colour = oklab(display);
    return {
      colour,
      display,
      share: (pixels[i] ?? 0) / total,
      lightness: light,
      suggested,
      chosen: chosen(colour) ?? suggested,
    };
  });
  const decided =
    colours.length === 1 ||
    byDarkness !== null ||
    entries.every((entry) => chosen(entry.colour) !== undefined);
  const verdict: Verdict =
    decided && entries.some((entry) => entry.chosen === 'lines') ? 'ready' : 'needsChoice';
  return {
    colours: entries,
    verdict,
    blackAndWhite: colours.every((c) => sameRgb(c, BLACK) || sameRgb(c, WHITE)),
  };
}

/** The base, or the lines, as the real engine names and slots them. */
function partInfo(kind: 'base' | 'colour'): MeshPartInfo {
  const base = kind === 'base';
  return {
    kind,
    colour: base ? 0 : 1,
    name: base ? 'Base' : 'Lines',
    display: base ? WHITE : BLACK,
    slot: base ? 1 : 2,
  };
}

/** One triangle per part: enough to exercise the buffers. */
function part(kind: 'base' | 'colour'): MeshPartBuffers {
  return {
    ...partInfo(kind),
    positions: new Float32Array([0, 0, 0, 1, 0, 0, 0, 1, 0]),
    indices: new Uint32Array([0, 1, 2]),
  };
}

function checkSettings(settings: AcrylicSettings): void {
  if (settings.version !== 1)
    throw new Error(`Unknown acrylic settings version ${settings.version}`);
  const { lineHeight, baseHeight, scale } = settings;
  if (!(lineHeight > 0 && lineHeight <= 10)) throw new Error(`Invalid line height: ${lineHeight}`);
  if (!(baseHeight >= 1 && baseHeight <= 10)) throw new Error(`Invalid base height: ${baseHeight}`);
  if (!(scale > 0)) throw new Error(`Invalid print scale: ${scale}`);
  const cutoff = settings.brightnessCutoff;
  if (!(cutoff >= 0 && cutoff <= 1)) throw new Error(`Invalid brightness cutoff: ${cutoff}`);
}

/** The model can be built: some colour is lines. */
function buildable(project: Project): ColourInventory {
  const colours = inventory(project);
  if (!colours.colours.some((c) => c.chosen === 'lines')) {
    throw new Error('No colour is set as lines, so there is nothing to raise');
  }
  return colours;
}

/**
 * An in-memory AcrylicEngineClient for tests. It follows the client
 * contract with canned geometry: every distinct fill is a detected colour,
 * gaps aren't looked for, and meshes and files are placeholders.
 */
export function createFakeAcrylicEngineClient(): AcrylicEngineClient {
  let project: Project | null = null;

  function open(): Project {
    if (project === null) throw new Error('No SVG is loaded');
    return project;
  }

  return {
    version: () => Promise.resolve('0.0.0-fake'),

    loadSvg: (svg): Promise<LoadedAcrylicSvg> =>
      attempt(() => {
        const analysed = analyse(svg);
        const loaded = { ...analysed, settings: defaultSettings(analysed.bounds) };
        project = loaded;
        return {
          bounds: loaded.bounds,
          settings: loaded.settings,
          inventory: inventory(loaded),
          width: loaded.width,
          height: loaded.height,
          outside: OUTSIDE,
        };
      }),

    setSettings: (settings) =>
      attempt(() => {
        checkSettings(settings);
        open().settings = settings;
      }),

    inventory: () => attempt(() => inventory(open())),

    detectedLabels: () => attempt(() => open().labels.slice()),

    report: (): Promise<AcrylicReport> =>
      attempt(() => {
        const p = open();
        const colours = buildable(p);
        const { width, height } = p.bounds;
        return {
          widthMm: width * p.settings.scale,
          heightMm: height * p.settings.scale,
          parts: [partInfo('base'), partInfo('colour')],
          colourWarning: !colours.blackAndWhite,
          inventory: colours,
        };
      }),

    mesh: (): Promise<MeshBuffers> =>
      attempt(() => {
        buildable(open());
        return { parts: [part('base'), part('colour')] };
      }),

    export3mf: (slicer, name) =>
      attempt(() => {
        buildable(open());
        return new TextEncoder().encode(`PK\u0003\u0004${slicer}:${name}`);
      }),

    exportStep: (name) =>
      attempt(() => {
        buildable(open());
        return new TextEncoder().encode(
          `ISO-10303-21;\nDATA;\n#1 = PRODUCT('${name}', '${name}', '', ());\nENDSEC;\nEND-ISO-10303-21;\n`,
        );
      }),

    dispose: () => {
      project = null;
    },
  };
}
