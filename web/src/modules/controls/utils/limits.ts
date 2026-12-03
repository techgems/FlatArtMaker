/** A control's range and step (SPEC "UI"). */
export interface Limit {
  readonly min: number;
  readonly max: number;
  readonly step: number;
}

/**
 * Every fixed numeric control's range. The engine rejects anything outside
 * its own. Output colours' range depends on the art: see `Controls`.
 */
export const LIMITS = {
  /** C: never 0. */
  colourHeight: { min: 0.1, max: 10, step: 0.05 },
  /** B: 0 means no base. */
  baseHeight: { min: 0, max: 10, step: 0.05 },
  /** The art's longest side, in mm (the X/Y size slider). */
  longestSide: { min: 20, max: 300, step: 1 },
  curveTolerance: { min: 0.005, max: 0.2, step: 0.005 },
} as const satisfies Record<string, Limit>;
