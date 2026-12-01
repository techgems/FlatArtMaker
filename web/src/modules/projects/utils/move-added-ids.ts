import type { Migration } from './record';

/** Where colours the user added started while there were at most 16 colours. */
const OLD_FIRST_ADDED = 16;
/** Where they start now (Rust's `OutputColourId::FIRST_ADDED`). */
const NEW_FIRST_ADDED = 0x8000;

/** The fields of each edit op that hold an output colour ID. */
const ID_FIELDS: Readonly<Record<string, readonly string[]>> = {
  map: ['output'],
  paintRegion: ['colour'],
  addOutput: ['id'],
  changeOutputColour: ['id'],
  deleteOutput: ['id', 'reassign_to'],
  rename: ['id'],
  setBase: ['id'],
};

function isObject(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

/** An old ID in the new scheme: automatic IDs stay, added ones move up. */
function moved(id: unknown): unknown {
  return typeof id === 'number' && id >= OLD_FIRST_ADDED
    ? id - OLD_FIRST_ADDED + NEW_FIRST_ADDED
    : id;
}

function moveOp(op: unknown): unknown {
  if (!isObject(op) || typeof op.op !== 'string') return op;
  if (op.op === 'reorder' && Array.isArray(op.order)) {
    return { ...op, order: op.order.map(moved) };
  }
  const fields = ID_FIELDS[op.op] ?? [];
  const next: Record<string, unknown> = { ...op };
  for (const field of fields) {
    if (field in next) next[field] = moved(next[field]);
  }
  return next;
}

/**
 * Version 1 → 2: colours the user added had IDs from 16, which an SVG's
 * automatic colours can now reach (it has no colour limit). Every such ID in
 * the edit log moves to the new range, so the project opens with the same colours.
 */
export const moveAddedIds: Migration = (record) => {
  const edits = record.edits;
  if (!isObject(edits) || !Array.isArray(edits.ops)) return record;
  return { ...record, edits: { ...edits, ops: edits.ops.map(moveOp) } };
};
