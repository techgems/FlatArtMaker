/** The longest time one step may cover, so a view that was hidden doesn't jump on return. */
const MAX_STEP_MS = 100;

/** A slow drift of the camera around the model until the user takes over. */
export interface IdlePan {
  /** True until `stop()` is called, and never true when the pan is disabled. */
  readonly active: boolean;
  /**
   * The angle in radians to turn by, given the current time in
   * milliseconds (a frame timestamp). 0 on the first call after a start
   * or a `pause()`, and always 0 once stopped.
   */
  step(now: number): number;
  /** Forgets the last frame time, so the next step starts from 0. */
  pause(): void;
  /** Ends the pan for good. */
  stop(): void;
}

export interface IdlePanOptions {
  /** False under reduced motion: the pan never starts. */
  readonly enabled: boolean;
  /** How long one full turn takes. */
  readonly turnSeconds: number;
}

export function createIdlePan({ enabled, turnSeconds }: IdlePanOptions): IdlePan {
  let active = enabled;
  let last: number | null = null;
  const radiansPerMs = (2 * Math.PI) / (turnSeconds * 1000);

  return {
    get active() {
      return active;
    },
    step(now: number): number {
      if (!active) return 0;
      const elapsed = last === null ? 0 : Math.min(Math.max(now - last, 0), MAX_STEP_MS);
      last = now;
      return elapsed * radiansPerMs;
    },
    pause(): void {
      last = null;
    },
    stop(): void {
      active = false;
      last = null;
    },
  };
}
