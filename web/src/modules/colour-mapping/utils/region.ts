/** A label map: one label per cell, row by row. */
export interface Grid {
  readonly width: number;
  readonly height: number;
  readonly labels: Uint16Array;
  readonly outside: number;
}

/**
 * The 4-connected area of the cell at `index`, as a mask (1 = in it), the
 * area a paint click there fills. `null` for outside or off the grid.
 */
export function regionAt(grid: Grid, index: number): Uint8Array | null {
  const { width, height, labels, outside } = grid;
  const label = labels[index];
  if (label === undefined || label === outside) return null;
  const mask = new Uint8Array(labels.length);
  const stack = [index];
  mask[index] = 1;
  while (stack.length > 0) {
    const i = stack.pop() ?? 0;
    const [x, y] = [i % width, Math.floor(i / width)];
    const neighbours = [
      x > 0 ? i - 1 : -1,
      x < width - 1 ? i + 1 : -1,
      y > 0 ? i - width : -1,
      y < height - 1 ? i + width : -1,
    ];
    for (const n of neighbours) {
      if (n >= 0 && mask[n] === 0 && labels[n] === label) {
        mask[n] = 1;
        stack.push(n);
      }
    }
  }
  return mask;
}

/** Cells of `mask` with a 4-neighbour outside it (or the grid edge): its outline. */
export function outline(mask: Uint8Array, width: number): Uint8Array {
  const edge = new Uint8Array(mask.length);
  const height = mask.length / width;
  mask.forEach((inside, i) => {
    if (inside === 0) return;
    const [x, y] = [i % width, Math.floor(i / width)];
    const out = (n: number, ok: boolean): boolean => !ok || mask[n] === 0;
    if (
      out(i - 1, x > 0) ||
      out(i + 1, x < width - 1) ||
      out(i - width, y > 0) ||
      out(i + width, y < height - 1)
    ) {
      edge[i] = 1;
    }
  });
  return edge;
}
