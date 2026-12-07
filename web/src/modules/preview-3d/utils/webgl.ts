/**
 * Whether this browser can draw WebGL at all. A page that shows a still
 * image until the model is ready asks first, so it can keep the image
 * rather than put up an empty canvas.
 */
export function supportsWebGl(): boolean {
  try {
    return document.createElement('canvas').getContext('webgl2') !== null;
  } catch {
    // Some browsers throw rather than return null when WebGL is switched off.
    return false;
  }
}
