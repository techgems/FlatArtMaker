import { describe, expect, it } from 'vitest';
import type { ColourPreview, EditOp } from '../../engine';
import { UNNAMED, applyLocally } from './optimistic';

const OUT = 0xffff;
const rgb = (r: number) => ({ r, g: 0, b: 0 });

/**
 * 0 0 1
 * 0 1 1     detected labels: 0 for colour 0, 1 and 2 for colour 1
 */
function preview(): ColourPreview {
  return {
    mapped: {
      width: 3,
      height: 2,
      outside: OUT,
      labels: new Uint16Array([0, 0, 1, 0, 1, 1]),
      palette: {
        colours: [
          { id: 0, name: 'Black', display: rgb(0) },
          { id: 1, name: 'Red', display: rgb(255) },
        ],
        base: 0,
      },
      detected: {
        colours: [
          { colour: { l: 0, a: 0, b: 0 }, pixels: 3 },
          { colour: { l: 0.6, a: 0.2, b: 0.1 }, pixels: 2 },
          { colour: { l: 0.5, a: 0.2, b: 0.1 }, pixels: 1 },
        ],
      },
      mapping: { targets: [0, 1, 1] },
      similarity: { colours: 3, edgeTones: 0, merges: [] },
    },
    droppedEdits: [],
  };
}

const detected = new Uint16Array([0, 0, 1, 0, 2, 1]);
const apply = (op: EditOp) => applyLocally(preview(), op, detected).mapped;

describe('applyLocally', () => {
  it('paints the clicked area', () => {
    const m = apply({ op: 'paintRegion', at: { x: 0.5, y: 1.5 }, colour: 1 });
    expect(Array.from(m.labels)).toEqual([1, 1, 1, 1, 1, 1]);
  });

  it('remaps the cells of one detected colour', () => {
    const m = apply({ op: 'map', detected: { l: 0.5, a: 0.2, b: 0.1 }, output: 0 });
    expect(Array.from(m.labels)).toEqual([0, 0, 1, 0, 0, 1]);
    expect(m.mapping.targets).toEqual([0, 1, 0]);
  });

  it('adds, recolours, renames, reorders and sets the base', () => {
    expect(apply({ op: 'addOutput', id: 16, display: rgb(9) }).palette.colours.at(-1)).toEqual({
      id: 16,
      name: UNNAMED,
      display: rgb(9),
    });
    expect(
      apply({ op: 'changeOutputColour', id: 1, display: rgb(7) }).palette.colours[1]?.display,
    ).toEqual(rgb(7));
    expect(apply({ op: 'rename', id: 1, name: 'Ruby' }).palette.colours[1]?.name).toBe('Ruby');
    expect(apply({ op: 'reorder', order: [1, 0] }).palette.colours.map((c) => c.id)).toEqual([
      1, 0,
    ]);
    expect(apply({ op: 'setBase', id: 1 }).palette.base).toBe(1);
  });

  it('deletes a colour, moving its cells, mapping and base to the target', () => {
    const m = apply({ op: 'deleteOutput', id: 0, reassign_to: 1 });
    expect(m.palette.colours.map((c) => c.id)).toEqual([1]);
    expect(Array.from(m.labels)).toEqual([1, 1, 1, 1, 1, 1]);
    expect(m.mapping.targets).toEqual([1, 1, 1]);
    expect(m.palette.base).toBe(1);
  });

  it('leaves pins and resets to the engine, and ignores unknown colours', () => {
    const before = preview();
    expect(applyLocally(before, { op: 'resetMapping', clear_paint: true }, detected)).toBe(before);
    const paint: EditOp = { op: 'paintRegion', at: { x: 0, y: 0 }, colour: 99 };
    expect(applyLocally(before, paint, detected)).toBe(before);
  });
});
