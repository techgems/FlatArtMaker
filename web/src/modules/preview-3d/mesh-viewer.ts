import type { MeshBuffers } from '../engine';

/**
 * Shows the printable model in 3D inside one container. The UI uses only
 * this; `createThreeMeshViewer` is the three.js implementation.
 */
export interface MeshViewer {
  /**
   * Replaces the model with `mesh`, one part per colour, keeping the
   * renderer and, after the first model, the camera.
   */
  show(mesh: MeshBuffers): void;
  /** Frees every GPU resource and removes the canvas. */
  dispose(): void;
}

/** How a viewer looks, fixed when it's made. */
export interface MeshViewerOptions {
  /**
   * The colour of the floor grid's lines, a CSS hex colour (`#rrggbb`) in
   * sRGB. The grid is drawn with transparency, so the page behind the
   * canvas (the view's backdrop) shows through.
   */
  readonly gridColour: string;
  /**
   * Whether the camera drifts slowly around the model until the user
   * touches the view. False under reduced motion.
   */
  readonly idlePan: boolean;
  /** Called once, the first time the user drags, scrolls or touches the view. */
  readonly onInteract?: () => void;
}

/** Makes a viewer that draws into `container`, sized to it. */
export type MeshViewerFactory = (container: HTMLElement, options: MeshViewerOptions) => MeshViewer;
