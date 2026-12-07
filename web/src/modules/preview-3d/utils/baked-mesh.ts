import type { DisplayMesh, DisplayPart } from '../mesh-viewer';

// Reads a mesh baked ahead of time by `web/scripts/bake-home-mesh.mjs`, so
// a page can show a model without the engine or any WASM. The script's own
// comment documents the layout; this file is the only reader of it.

/** "SSM2", the first four bytes of every baked mesh. */
const MAGIC = 0x53_53_4d_32;
const HEADER = 24;
const ROW = 12;

/** Rounded up to the next multiple of four, as the writer pads each section. */
const aligned = (bytes: number): number => (bytes + 3) & ~3;

function fail(why: string): never {
  throw new Error(`this baked mesh can't be read: ${why}`);
}

/**
 * The parts of a baked mesh, ready for `MeshViewer.show`. Positions are
 * stored as whole numbers on a shared grid and spread back out here, which
 * is the one copy this makes; indices are laid over `bytes` as they are.
 */
export function readBakedMesh(bytes: ArrayBuffer): DisplayMesh {
  if (bytes.byteLength < HEADER) fail('it is too short to hold a header');
  const view = new DataView(bytes);
  if (view.getUint32(0) !== MAGIC) fail('it does not start with "SSM2"');

  const count = view.getUint32(4, true);
  const origin = [8, 12, 16].map((at) => view.getFloat32(at, true));
  const scale = view.getFloat32(20, true);
  if (bytes.byteLength < HEADER + count * ROW) fail(`it promises ${count} parts but ends early`);

  const parts: DisplayPart[] = [];
  let at = HEADER + count * ROW;
  for (let index = 0; index < count; index++) {
    const row = HEADER + index * ROW;
    const display = {
      r: view.getUint8(row),
      g: view.getUint8(row + 1),
      b: view.getUint8(row + 2),
    };
    const wide = (view.getUint8(row + 3) & 1) === 1;
    const vertices = view.getUint32(row + 4, true);
    const length = view.getUint32(row + 8, true);

    const positionBytes = aligned(vertices * 3 * 2);
    const indexBytes = aligned(length * (wide ? 4 : 2));
    if (at + positionBytes + indexBytes > bytes.byteLength) fail(`part ${index} runs past the end`);

    const quantised = new Uint16Array(bytes, at, vertices * 3);
    const positions = new Float32Array(quantised.length);
    for (const [slot, value] of quantised.entries()) {
      positions[slot] = (origin[slot % 3] ?? 0) + value * scale;
    }
    at += positionBytes;
    const indices = wide ? new Uint32Array(bytes, at, length) : new Uint16Array(bytes, at, length);
    at += indexBytes;
    parts.push({ display, positions, indices });
  }
  return { parts };
}

/** The first two bytes of a gzip member. */
function isGzip(bytes: ArrayBuffer): boolean {
  const head = new Uint8Array(bytes, 0, Math.min(2, bytes.byteLength));
  return head[0] === 0x1f && head[1] === 0x8b;
}

async function ungzip(bytes: ArrayBuffer): Promise<ArrayBuffer> {
  if (typeof DecompressionStream === 'undefined') fail('this browser cannot unpack gzip');
  const unpacked = new Blob([bytes]).stream().pipeThrough(new DecompressionStream('gzip'));
  return new Response(unpacked).arrayBuffer();
}

/**
 * Fetches a baked mesh and unpacks it. The baking script gzips the file,
 * since a CDN won't compress an unknown binary type, but some servers
 * unpack it on the way out, so this looks at what actually arrived rather
 * than trusting either. Anything that fails leaves the caller to keep
 * whatever it was showing.
 */
export async function fetchBakedMesh(url: string, signal?: AbortSignal): Promise<DisplayMesh> {
  const response = await fetch(url, { signal });
  if (!response.ok) fail(`fetching it answered ${response.status}`);
  const bytes = await response.arrayBuffer();
  return readBakedMesh(isGzip(bytes) ? await ungzip(bytes) : bytes);
}
