import type { MeshViewerFactory } from './mesh-viewer';

/**
 * Fetches the viewer's code. three.js is a large chunk, so every page that
 * shows a model loads it this way, and only when it's needed.
 */
export function loadMeshViewer(): Promise<MeshViewerFactory> {
  return import('./three-mesh-viewer').then((module) => module.createThreeMeshViewer);
}
