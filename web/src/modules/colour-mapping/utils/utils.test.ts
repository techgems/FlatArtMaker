import { describe, expect, it } from 'vitest';
import type { EditOp, SimilarityTree } from '../../engine';
import { fromHex, fromOklab, nearest, toHex, toOklab } from './colour';
import { EMPTY_LOG, canRedo, canUndo, nextOutputId, pins, push, redo, undo } from './edit-log';
import { outline, regionAt } from './region';
import { groups, members, nextMerge } from './similarity';

const rename = (name: string): EditOp => ({ op: 'rename', id: 0, name });

describe('edit log', () => {
  it('undoes and redoes by moving the position, and a new edit drops the redo', () => {
    let log = [rename('A'), rename('B'), rename('C')].reduce(push, EMPTY_LOG);
    expect(log.position).toBe(3);
    expect(canRedo(log)).toBe(false);
    log = undo(undo(log));
    expect(log.position).toBe(1);
    expect(log.ops).toHaveLength(3);
    log = redo(log);
    expect(log.position).toBe(2);
    log = push(log, rename('D'));
    expect(log.ops.map((op) => (op.op === 'rename' ? op.name : ''))).toEqual(['A', 'B', 'D']);
    expect(canRedo(log)).toBe(false);
    expect(undo(undo(undo(undo(log))))).toEqual({ ...log, position: 0 });
    expect(canUndo(EMPTY_LOG)).toBe(false);
  });

  it('gives added colours IDs from 0x8000, past every one ever added', () => {
    expect(nextOutputId(EMPTY_LOG)).toBe(0x8000);
    const id = 0x8000 + 4;
    const added = push(EMPTY_LOG, { op: 'addOutput', id, display: { r: 0, g: 0, b: 0 } });
    expect(nextOutputId(undo(added))).toBe(id + 1);
  });

  it('lists only active pins', () => {
    const pin: EditOp = { op: 'pinDetected', colour: { l: 0.5, a: 0, b: 0 } };
    const log = push(EMPTY_LOG, pin);
    expect(pins(log)).toEqual([{ l: 0.5, a: 0, b: 0 }]);
    expect(pins(undo(log))).toEqual([]);
  });
});

describe('similarity (as in flatart-domain)', () => {
  const merge = (a: number, b: number, distance: number) => ({
    joined: [a, b] as [number, number],
    distance,
  });
  /** 0 and 2 join first (group 4), then 1 and 3 (group 5), then both. */
  const tree: SimilarityTree = {
    colours: 4,
    edgeTones: 0,
    merges: [merge(0, 2, 1), merge(1, 3, 5), merge(4, 5, 30)],
  };
  /** Like `tree`, but 2 and 3 are edge tones folded into 0 and 1. */
  const folded: SimilarityTree = {
    colours: 4,
    edgeTones: 2,
    merges: [merge(0, 2, 40), merge(1, 3, 35), merge(4, 5, 30)],
  };

  it('cuts at any count', () => {
    expect(groups(tree, 4)).toEqual([[0], [1], [2], [3]]);
    expect(groups(tree, 3)).toEqual([[0, 2], [1], [3]]);
    expect(groups(tree, 2)).toEqual([
      [0, 2],
      [1, 3],
    ]);
    expect(groups(tree, 1)).toEqual([[0, 1, 2, 3]]);
    expect(groups(tree, 0)).toEqual([[0, 1, 2, 3]]);
    expect(groups(tree, 9)).toHaveLength(4);
  });

  it('previews the merge a lower count adds, never a fold', () => {
    expect(nextMerge(tree, 4)).toEqual(merge(0, 2, 1));
    expect(nextMerge(tree, 2)).toEqual(merge(4, 5, 30));
    expect(nextMerge(tree, 1)).toBeUndefined();
    expect(nextMerge(tree, 9)).toBeUndefined();
    expect(groups(folded, 9)).toEqual([
      [0, 2],
      [1, 3],
    ]);
    expect(nextMerge(folded, 4)).toBeUndefined();
    expect(nextMerge(folded, 3)).toBeUndefined();
    expect(nextMerge(folded, 2)).toEqual(merge(4, 5, 30));
  });

  it('lists the detected colours in a merged group', () => {
    expect(members(tree, 5)).toEqual([1, 3]);
    expect(members(tree, 6)).toEqual([0, 1, 2, 3]);
    expect(members(tree, 2)).toEqual([2]);
  });
});

describe('colours', () => {
  it('finds the nearest colour, for taking over a deleted one', () => {
    const swatch = (r: number, g: number, b: number) => ({ display: { r, g, b } });
    const [black, red, white] = [swatch(0, 0, 0), swatch(220, 20, 20), swatch(255, 255, 255)];
    expect(nearest({ r: 240, g: 60, b: 40 }, [black, red, white])).toBe(red);
    expect(nearest({ r: 230, g: 230, b: 230 }, [black, red, white])).toBe(white);
    expect(nearest({ r: 0, g: 0, b: 0 }, [])).toBeUndefined();
  });

  it('reads and writes hex', () => {
    expect(toHex({ r: 240, g: 150, b: 40 })).toBe('#f09628');
    expect(fromHex('#F09628')).toEqual({ r: 240, g: 150, b: 40 });
    expect(fromHex('fff')).toEqual({ r: 255, g: 255, b: 255 });
    expect(fromHex('#12')).toBeNull();
  });

  it('round-trips sRGB through OKLab', () => {
    for (const rgb of [
      { r: 0, g: 0, b: 0 },
      { r: 255, g: 255, b: 255 },
      { r: 240, g: 150, b: 40 },
      { r: 12, g: 200, b: 99 },
    ]) {
      expect(fromOklab(toOklab(rgb))).toEqual(rgb);
    }
    // White is L = 1 with no chroma.
    const white = toOklab({ r: 255, g: 255, b: 255 });
    expect(white.l).toBeCloseTo(1, 4);
    expect(Math.abs(white.a) + Math.abs(white.b)).toBeLessThan(1e-4);
  });
});

describe('regions', () => {
  // 0 0 1
  // 1 0 1
  // 1 1 X   (X outside)
  const grid = {
    width: 3,
    height: 3,
    labels: new Uint16Array([0, 0, 1, 1, 0, 1, 1, 1, 9]),
    outside: 9,
  };

  it('finds the 4-connected area a paint click fills', () => {
    expect(Array.from(regionAt(grid, 0) ?? [])).toEqual([1, 1, 0, 0, 1, 0, 0, 0, 0]);
    // The two 1-areas touch only at a corner, so they're separate.
    expect(Array.from(regionAt(grid, 2) ?? [])).toEqual([0, 0, 1, 0, 0, 1, 0, 0, 0]);
    expect(regionAt(grid, 8)).toBeNull();
  });

  it('outlines an area by its edge cells', () => {
    const mask = new Uint8Array([1, 1, 1, 1, 1, 1, 1, 1, 1]);
    expect(Array.from(outline(mask, 3))).toEqual([1, 1, 1, 1, 0, 1, 1, 1, 1]);
  });
});
