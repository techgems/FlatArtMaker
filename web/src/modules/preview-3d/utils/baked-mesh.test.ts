import { describe, expect, it } from 'vitest';
import { readBakedMesh } from './baked-mesh';

interface FakePart {
  readonly colour: readonly [number, number, number];
  readonly quantised: readonly number[];
  readonly indices: readonly number[];
  readonly wide?: boolean;
}

/** Writes the layout `bake-home-mesh.mjs` produces, so the reader is tested against it. */
function bake(parts: readonly FakePart[], origin: readonly number[], scale: number): ArrayBuffer {
  const aligned = (bytes: number): number => (bytes + 3) & ~3;
  const sizes = parts.map((part) => ({
    positions: aligned(part.quantised.length * 2),
    indices: aligned(part.indices.length * (part.wide === true ? 4 : 2)),
  }));
  const header = 24 + parts.length * 12;
  const bytes = new ArrayBuffer(
    header + sizes.reduce((total, s) => total + s.positions + s.indices, 0),
  );
  const view = new DataView(bytes);
  view.setUint32(0, 0x53_53_4d_32);
  view.setUint32(4, parts.length, true);
  origin.forEach((value, axis) => view.setFloat32(8 + axis * 4, value, true));
  view.setFloat32(20, scale, true);

  let at = header;
  parts.forEach((part, index) => {
    const row = 24 + index * 12;
    part.colour.forEach((value, channel) => view.setUint8(row + channel, value));
    view.setUint8(row + 3, part.wide === true ? 1 : 0);
    view.setUint32(row + 4, part.quantised.length / 3, true);
    view.setUint32(row + 8, part.indices.length, true);
    new Uint16Array(bytes, at, part.quantised.length).set(part.quantised);
    at += sizes[index]?.positions ?? 0;
    if (part.wide === true) new Uint32Array(bytes, at, part.indices.length).set(part.indices);
    else new Uint16Array(bytes, at, part.indices.length).set(part.indices);
    at += sizes[index]?.indices ?? 0;
  });
  return bytes;
}

const ONE: FakePart = {
  colour: [255, 128, 0],
  quantised: [0, 0, 0, 100, 0, 0, 0, 100, 0],
  indices: [0, 1, 2],
};

describe('readBakedMesh', () => {
  it('spreads the quantised positions back onto the model’s own grid', () => {
    const { parts } = readBakedMesh(bake([ONE], [-5, -5, 0], 0.5));
    expect([...(parts[0]?.positions ?? [])]).toEqual([-5, -5, 0, 45, -5, 0, -5, 45, 0]);
  });

  it('reads each part’s colour and indices', () => {
    const { parts } = readBakedMesh(bake([ONE], [0, 0, 0], 1));
    expect(parts).toHaveLength(1);
    expect(parts[0]?.display).toEqual({ r: 255, g: 128, b: 0 });
    expect([...(parts[0]?.indices ?? [])]).toEqual([0, 1, 2]);
    expect(parts[0]?.indices).toBeInstanceOf(Uint16Array);
  });

  it('reads 32-bit indices when a part is flagged wide', () => {
    const { parts } = readBakedMesh(bake([{ ...ONE, wide: true }], [0, 0, 0], 1));
    expect(parts[0]?.indices).toBeInstanceOf(Uint32Array);
    expect([...(parts[0]?.indices ?? [])]).toEqual([0, 1, 2]);
  });

  it('keeps several parts apart, whatever their padding', () => {
    // One index each, so both sections need their padding to line up.
    const odd: FakePart = { colour: [1, 2, 3], quantised: [1, 2, 3], indices: [0] };
    const { parts } = readBakedMesh(bake([odd, ONE], [0, 0, 0], 2));
    expect(parts).toHaveLength(2);
    expect([...(parts[0]?.positions ?? [])]).toEqual([2, 4, 6]);
    expect(parts[1]?.display).toEqual({ r: 255, g: 128, b: 0 });
    expect([...(parts[1]?.indices ?? [])]).toEqual([0, 1, 2]);
  });

  it('refuses anything that is not a baked mesh', () => {
    expect(() => readBakedMesh(new ArrayBuffer(4))).toThrow(/too short/);
    expect(() => readBakedMesh(new ArrayBuffer(64))).toThrow(/SSM2/);
  });

  it('refuses a file that ends in the middle of a part', () => {
    const whole = bake([ONE], [0, 0, 0], 1);
    expect(() => readBakedMesh(whole.slice(0, whole.byteLength - 8))).toThrow(/past the end/);
  });
});
