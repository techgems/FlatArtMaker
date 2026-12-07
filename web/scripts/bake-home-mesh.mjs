// Bakes the home page's hero model: a 3MF from the CLI becomes the compact
// binary that `modules/home/utils/baked-mesh.ts` reads. The home page shows
// the model without loading the engine or any WASM.
//
//   cargo run --release -p step-studio-cli -- \
//     fixtures/dragonite/dragonite-colored.svg dragonite.3mf --slicer prusa
//   node web/scripts/bake-home-mesh.mjs dragonite.3mf web/public/home/dragonite-model.ssm
//
// The bytes are gzipped inside the file rather than left to the CDN, which
// does not compress an unknown binary type; the browser unpacks them with
// `DecompressionStream`. The name deliberately isn't `.gz`: a server that
// recognised it would set `Content-Encoding` and unpack it on the way out.
//
// See .claude/work-split/done/32-home-hero-live-model.md for the whole
// procedure, including the poster image.
import { readFileSync, writeFileSync } from 'node:fs';
import { gzipSync, inflateRawSync } from 'node:zlib';

/** The part of a 3MF that holds the model. */
const MODEL_ENTRY = '3D/3dmodel.model';

/**
 * The one file we want, out of a zip (a 3MF is a zip). Reads the local
 * header of each entry in turn; our own writer makes these files, so only
 * "stored" and "deflate" appear.
 */
function unzip(zip, wanted) {
  for (let at = 0; at + 30 <= zip.length;) {
    if (zip.readUInt32LE(at) !== 0x04034b50) break;
    const method = zip.readUInt16LE(at + 8);
    const compressed = zip.readUInt32LE(at + 18);
    const nameLength = zip.readUInt16LE(at + 26);
    const extraLength = zip.readUInt16LE(at + 28);
    const name = zip.toString('utf8', at + 30, at + 30 + nameLength);
    const start = at + 30 + nameLength + extraLength;
    if (name === wanted) {
      const bytes = zip.subarray(start, start + compressed);
      return method === 0 ? bytes : inflateRawSync(bytes);
    }
    at = start + compressed;
  }
  throw new Error(`${wanted} is not in the 3MF`);
}

/** Every match of `pattern`, as its capture groups. */
function* each(pattern, text) {
  for (const match of text.matchAll(pattern)) yield match;
}

function parseModel(xml) {
  const colours = [...each(/<m:color\b[^>]*\bcolor="#([0-9A-Fa-f]{6})/g, xml)].map(([, hex]) => [
    Number.parseInt(hex.slice(0, 2), 16),
    Number.parseInt(hex.slice(2, 4), 16),
    Number.parseInt(hex.slice(4, 6), 16),
  ]);
  if (colours.length === 0) throw new Error('the 3MF has no colour group');

  const vertices = [];
  for (const [, x, y, z] of each(
    /<vertex\b[^>]*\bx="([^"]*)"[^>]*\by="([^"]*)"[^>]*\bz="([^"]*)"/g,
    xml,
  )) {
    vertices.push(Number(x), Number(y), Number(z));
  }

  // One list of triangles per colour entry: p1 indexes the colour group.
  const parts = colours.map(() => []);
  for (const [, v1, v2, v3, p1] of each(
    /<triangle\b[^>]*\bv1="(\d+)"[^>]*\bv2="(\d+)"[^>]*\bv3="(\d+)"[^>]*\bp1="(\d+)"/g,
    xml,
  )) {
    const part = parts[Number(p1)];
    if (part === undefined) throw new Error(`a triangle names colour ${p1}, which has none`);
    part.push(Number(v1), Number(v2), Number(v3));
  }
  return { colours, vertices, parts };
}

/**
 * True for a triangle whose outward face points straight down: the
 * underside of a part, which the hero's camera never comes near. Three.js
 * culls back faces anyway, so dropping them changes nothing on screen.
 */
function facesDown(triangles, at, vertices) {
  const [a, b, c] = [triangles[at], triangles[at + 1], triangles[at + 2]];
  const point = (v) => [vertices[v * 3], vertices[v * 3 + 1], vertices[v * 3 + 2]];
  const [ax, ay, az] = point(a);
  const [bx, by, bz] = point(b);
  const [cx, cy, cz] = point(c);
  const [ux, uy, uz] = [bx - ax, by - ay, bz - az];
  const [vx, vy, vz] = [cx - ax, cy - ay, cz - az];
  const normal = [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx];
  const length = Math.hypot(...normal);
  return length > 0 && normal[2] / length < -0.99;
}

/**
 * One part's own vertices and indices: the 3MF shares one vertex list
 * across every part, so each part is renumbered from zero, and its
 * undersides are left out.
 */
function compact(triangles, vertices) {
  const seen = new Map();
  const positions = [];
  const indices = [];
  for (let at = 0; at < triangles.length; at += 3) {
    if (facesDown(triangles, at, vertices)) continue;
    for (const vertex of triangles.slice(at, at + 3)) {
      let index = seen.get(vertex);
      if (index === undefined) {
        index = positions.length / 3;
        seen.set(vertex, index);
        positions.push(vertices[vertex * 3], vertices[vertex * 3 + 1], vertices[vertex * 3 + 2]);
      }
      indices.push(index);
    }
  }
  return { positions, indices };
}

/** The box every part sits in, as the origin and one scale for all three axes. */
function frame(parts) {
  const low = [Infinity, Infinity, Infinity];
  const high = [-Infinity, -Infinity, -Infinity];
  for (const { positions } of parts) {
    for (const [at, value] of positions.entries()) {
      const axis = at % 3;
      low[axis] = Math.min(low[axis], value);
      high[axis] = Math.max(high[axis], value);
    }
  }
  const extent = Math.max(...high.map((h, axis) => h - low[axis]), Number.EPSILON);
  return { origin: low, scale: extent / 0xff_ff };
}

/** Rounded up to the next multiple of four, so every section stays aligned. */
const aligned = (bytes) => (bytes + 3) & ~3;

/**
 * The file, little-endian throughout:
 *
 * ```
 *  0  "SSM2"
 *  4  u32  part count
 *  8  f32  origin x, y, z      positions are origin + value * scale
 * 20  f32  scale
 * 24  per part, 12 bytes: u8 red, green, blue; u8 flags (bit 0: 32-bit
 *     indices); u32 vertex count; u32 index count
 * ```
 *
 * then each part's positions (three u16 a vertex) and indices in turn,
 * each padded to four bytes, so the reader can lay views straight onto
 * the buffer with no copying.
 */
function pack(parts, { origin, scale }) {
  const header = 24 + parts.length * 12;
  const sizes = parts.map((part) => ({
    positions: aligned(part.positions.length * 2),
    indices: aligned(part.indices.length * (part.wide ? 4 : 2)),
  }));
  const body = sizes.reduce((total, s) => total + s.positions + s.indices, 0);
  const buffer = new ArrayBuffer(header + body);
  const view = new DataView(buffer);
  new Uint8Array(buffer).set([0x53, 0x53, 0x4d, 0x32]); // "SSM2"
  view.setUint32(4, parts.length, true);
  for (const [axis, value] of origin.entries()) view.setFloat32(8 + axis * 4, value, true);
  view.setFloat32(20, scale, true);

  let at = header;
  for (const [index, part] of parts.entries()) {
    const row = 24 + index * 12;
    for (const [channel, value] of part.colour.entries()) view.setUint8(row + channel, value);
    view.setUint8(row + 3, part.wide ? 1 : 0);
    view.setUint32(row + 4, part.positions.length / 3, true);
    view.setUint32(row + 8, part.indices.length, true);
    const quantised = new Uint16Array(buffer, at, part.positions.length);
    for (const [slot, value] of part.positions.entries()) {
      quantised[slot] = Math.round((value - origin[slot % 3]) / scale);
    }
    at += sizes[index].positions;
    const indices = part.wide
      ? new Uint32Array(buffer, at, part.indices.length)
      : new Uint16Array(buffer, at, part.indices.length);
    indices.set(part.indices);
    at += sizes[index].indices;
  }
  return new Uint8Array(buffer);
}

const [input, output] = process.argv.slice(2);
if (input === undefined || output === undefined) {
  console.error('usage: node bake-home-mesh.mjs <input.3mf> <output.ssm>');
  process.exit(2);
}

const { colours, vertices, parts } = parseModel(
  unzip(readFileSync(input), MODEL_ENTRY).toString('utf8'),
);
const baked = parts
  .map((triangles, index) => ({ colour: colours[index], ...compact(triangles, vertices) }))
  // A colour can end up with no triangles; the viewer has nothing to draw for it.
  .filter((part) => part.indices.length > 0)
  .map((part) => ({ ...part, wide: part.positions.length / 3 > 0x1_00_00 }));
const bytes = pack(baked, frame(baked));
const packed = gzipSync(bytes, { level: 9 });
writeFileSync(output, packed);

const kB = (size) => `${(size / 1024).toFixed(0)} kB`;
const triangles = baked.reduce((total, p) => total + p.indices.length / 3, 0);
console.log(
  `${output}: ${baked.length} parts, ${triangles.toLocaleString()} triangles, ` +
    `${kB(packed.length)} on the wire (${kB(bytes.length)} unpacked)`,
);
