import type { Rgb } from '../engine';
import type { SwayOptions } from './utils/sway';

/**
 * All a viewer needs of one part to draw it. `MeshBuffers` from the engine
 * satisfies this, and so does a mesh baked ahead of time, which is how the
 * home page shows a model without loading the engine.
 */
export interface DisplayPart {
  /** The colour to paint this part, as the UI shows it. */
  readonly display: Rgb;
  /** Three numbers a vertex, in millimetres. */
  readonly positions: Float32Array;
  /** Three indices a triangle, into `positions`. */
  readonly indices: Uint16Array | Uint32Array;
}

/** A model to draw: one part per colour. */
export interface DisplayMesh {
  readonly parts: readonly DisplayPart[];
}

/**
 * Shows a printable model in 3D inside one container. The UI uses only
 * this; `createThreeMeshViewer` is the three.js implementation.
 */
export interface MeshViewer {
  /**
   * Replaces the model with `mesh`, one part per colour, keeping the
   * renderer and, after the first model, the camera.
   */
  show(mesh: DisplayMesh): void;
  /** Frees every GPU resource and removes the canvas. */
  dispose(): void;
}

/** How a viewer looks and moves, fixed when it's made. */
export interface MeshViewerOptions {
  /**
   * The colour of the floor grid's lines, a CSS hex colour (`#rrggbb`) in
   * sRGB. The grid is drawn with transparency, so the page behind the
   * canvas (the view's backdrop) shows through.
   */
  readonly gridColour: string;
  /**
   * Whether the camera moves on its own until the user touches the view.
   * False under reduced motion.
   */
  readonly idlePan: boolean;
  /**
   * Given, the idle motion is a small sway around the fitted view instead
   * of a full orbit: for a view the visitor only looks at.
   */
  readonly sway?: SwayOptions;
  /**
   * False to leave out the orbit controls, so the view takes no pointer,
   * wheel or touch input and never captures the page's scroll. Default true.
   */
  readonly interactive?: boolean;
  /** Called once, the first time the user drags, scrolls or touches the view. */
  readonly onInteract?: () => void;
}

/** Makes a viewer that draws into `container`, sized to it. */
export type MeshViewerFactory = (container: HTMLElement, options: MeshViewerOptions) => MeshViewer;
