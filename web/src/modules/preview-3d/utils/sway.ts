/** How far the camera swings either side of the view it was fitted to. */
export interface SwayOptions {
  /** Half the left-to-right swing, in degrees. */
  readonly azimuthDegrees: number;
  /** Half the up-and-down swing, in degrees. */
  readonly elevationDegrees: number;
  /** How long one full figure takes. */
  readonly cycleSeconds: number;
}

/** Where the camera should be, as angles from the view it was fitted to. */
export interface SwayAngles {
  /** Radians around the up axis. */
  readonly azimuth: number;
  /** Radians above and below. */
  readonly elevation: number;
}

const RADIANS = Math.PI / 180;

/**
 * A slow, endless tumble: the two angles are a quarter cycle apart, so the
 * camera traces an ellipse around the fitted view and eases at each end
 * instead of turning a corner. Unlike an orbit this is absolute, so a
 * dropped or late frame can't make the motion drift.
 */
export function swayAt(elapsedMs: number, options: SwayOptions): SwayAngles {
  const { azimuthDegrees, elevationDegrees, cycleSeconds } = options;
  const turn = (2 * Math.PI * elapsedMs) / (cycleSeconds * 1000);
  return {
    azimuth: azimuthDegrees * RADIANS * Math.sin(turn),
    elevation: elevationDegrees * RADIANS * Math.cos(turn),
  };
}
