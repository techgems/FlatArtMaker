import type { ColourPreview, EditOp, MappedPreview, Oklab, OutputColour } from '../../engine';
import { regionAt } from './region';

/** A name for a colour the engine hasn't named yet. */
export const UNNAMED = 'New';

const same = (a: Oklab, b: Oklab): boolean => a.l === b.l && a.a === b.a && a.b === b.b;

/** Every cell labelled `from` (or, with `where`, only where it says) relabelled `to`. */
function relabel(
  labels: Uint16Array,
  from: number,
  to: number,
  where: (i: number) => boolean = () => true,
): Uint16Array {
  const next = labels.slice();
  next.forEach((label, i) => {
    if (label === from && where(i)) next[i] = to;
  });
  return next;
}

function withPalette(
  mapped: MappedPreview,
  colours: OutputColour[],
  base = mapped.palette.base,
): MappedPreview {
  return { ...mapped, palette: { colours, base } };
}

/**
 * `preview` with `op` applied as far as it can be without the engine, so an
 * edit shows at once. The engine's own result replaces it a moment later;
 * pins and resets, which need detection or the automatic mapping, wait for it.
 * `detected` is the detected label map, for remapping a detected colour.
 */
export function applyLocally(
  preview: ColourPreview,
  op: EditOp,
  detected: Uint16Array | null,
): ColourPreview {
  const { mapped } = preview;
  const colours = mapped.palette.colours;
  const has = (id: number): boolean => colours.some((c) => c.id === id);
  const next = (m: MappedPreview): ColourPreview => ({ ...preview, mapped: m });

  switch (op.op) {
    case 'paintRegion': {
      if (!has(op.colour)) return preview;
      const [x, y] = [Math.floor(op.at.x), Math.floor(op.at.y)];
      if (x < 0 || y < 0 || x >= mapped.width || y >= mapped.height) return preview;
      const mask = regionAt(mapped, y * mapped.width + x);
      if (mask === null) return preview;
      const labels = mapped.labels.slice();
      mask.forEach((inside, i) => {
        if (inside === 1) labels[i] = op.colour;
      });
      return next({ ...mapped, labels });
    }
    case 'map': {
      const index = mapped.detected.colours.findIndex((d) => same(d.colour, op.detected));
      const old = mapped.mapping.targets[index];
      if (index < 0 || old === undefined || !has(op.output)) return preview;
      const targets = mapped.mapping.targets.map((t, i) => (i === index ? op.output : t));
      const labels = detected
        ? relabel(mapped.labels, old, op.output, (i) => detected[i] === index)
        : mapped.labels;
      return next({ ...mapped, mapping: { targets }, labels });
    }
    case 'addOutput':
      if (has(op.id)) return preview;
      return next(
        withPalette(mapped, [...colours, { id: op.id, name: UNNAMED, display: op.display }]),
      );
    case 'changeOutputColour':
      return next(
        withPalette(
          mapped,
          colours.map((c) => (c.id === op.id ? { ...c, display: op.display } : c)),
        ),
      );
    case 'rename':
      return next(
        withPalette(
          mapped,
          colours.map((c) => (c.id === op.id ? { ...c, name: op.name } : c)),
        ),
      );
    case 'deleteOutput': {
      if (!has(op.id) || !has(op.reassign_to) || op.id === op.reassign_to) return preview;
      const targets = mapped.mapping.targets.map((t) => (t === op.id ? op.reassign_to : t));
      const base = mapped.palette.base === op.id ? op.reassign_to : mapped.palette.base;
      return next({
        ...withPalette(
          mapped,
          colours.filter((c) => c.id !== op.id),
          base,
        ),
        mapping: { targets },
        labels: relabel(mapped.labels, op.id, op.reassign_to),
      });
    }
    case 'setBase':
      return next(withPalette(mapped, colours, op.id));
    case 'reorder': {
      const ordered = op.order.flatMap((id) => colours.filter((c) => c.id === id));
      const rest = colours.filter((c) => !op.order.includes(c.id));
      return next(withPalette(mapped, [...ordered, ...rest]));
    }
    case 'pinDetected':
    case 'resetMapping':
      return preview;
    default: {
      const unknown: never = op;
      return unknown;
    }
  }
}
