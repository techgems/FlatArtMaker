import type { EditLog, EditOp, Oklab, OutputColourId } from '../../engine';

/** IDs below this are the automatic colours (SPEC "Stable IDs"); as Rust's `OutputColourId::FIRST_ADDED`. */
export const FIRST_ADDED_ID = 0x8000;

export const EMPTY_LOG: EditLog = { ops: [], position: 0 };

/** Adds `op`; anything that could have been redone is discarded. */
export function push(log: EditLog, op: EditOp): EditLog {
  return { ops: [...log.ops.slice(0, log.position), op], position: log.position + 1 };
}

export function canUndo(log: EditLog): boolean {
  return log.position > 0;
}

export function canRedo(log: EditLog): boolean {
  return log.position < log.ops.length;
}

export function undo(log: EditLog): EditLog {
  return canUndo(log) ? { ...log, position: log.position - 1 } : log;
}

export function redo(log: EditLog): EditLog {
  return canRedo(log) ? { ...log, position: log.position + 1 } : log;
}

/**
 * An unused ID for a new output colour: one past the highest ever added
 * (redoable ones included), and never below `FIRST_ADDED_ID`.
 */
export function nextOutputId(log: EditLog): OutputColourId {
  const highest = log.ops.reduce(
    (max, op) => (op.op === 'addOutput' ? Math.max(max, op.id + 1) : max),
    0,
  );
  return Math.max(highest, FIRST_ADDED_ID);
}

/** The active eyedropper pins: detection depends on them. */
export function pins(log: EditLog): Oklab[] {
  return log.ops
    .slice(0, log.position)
    .flatMap((op) => (op.op === 'pinDetected' ? [op.colour] : []));
}
