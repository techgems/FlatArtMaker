/** Used when the model's size isn't known yet: 10 mm cells. */
const DEFAULT_CELL = 10;

/** The 1, 2, 5 steps within each power of ten. */
const STEPS = [1, 2, 5] as const;

/**
 * A grid cell size (in model units, millimetres) that is a round number
 * and puts about `cellsAcrossModel` cells across a model `modelSize` wide:
 * the largest of 1, 2, 5 × 10ⁿ that fits.
 */
export function gridCell(modelSize: number, cellsAcrossModel = 8): number {
  if (!(modelSize > 0) || !Number.isFinite(modelSize)) return DEFAULT_CELL;
  const target = modelSize / cellsAcrossModel;
  const decade = 10 ** Math.floor(Math.log10(target));
  let cell = decade;
  for (const step of STEPS) {
    if (step * decade <= target) cell = step * decade;
  }
  return cell;
}
