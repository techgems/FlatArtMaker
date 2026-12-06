// The floor grid's shader source: plain strings, so this file imports no
// three.js. `three-mesh-viewer.ts` builds the material from them.

/** Passes each vertex's world position on the floor (x, y) to the fragment shader. */
export const GRID_VERTEX = /* glsl */ `
varying vec2 vFloor;

void main() {
  vFloor = (modelMatrix * vec4(position, 1.0)).xy;
  gl_Position = projectionMatrix * viewMatrix * modelMatrix * vec4(position, 1.0);
}
`;

/**
 * Anti-aliased lines every `uCell`, a stronger one every fifth cell, fading
 * to nothing at `uFade` from `uCentre`, so the grid has no hard edge.
 */
export const GRID_FRAGMENT = /* glsl */ `
uniform vec3 uColour;
uniform float uCell;
uniform float uFade;
uniform vec2 uCentre;
varying vec2 vFloor;

// 1 on a line, 0 between lines, one pixel wide whatever the distance.
float lines(float cell) {
  vec2 coord = vFloor / cell;
  vec2 distanceToLine = abs(fract(coord - 0.5) - 0.5) / fwidth(coord);
  return 1.0 - min(min(distanceToLine.x, distanceToLine.y), 1.0);
}

void main() {
  float minor = lines(uCell) * 0.35;
  float major = lines(uCell * 5.0) * 0.7;
  float fade = 1.0 - smoothstep(0.25, 1.0, length(vFloor - uCentre) / uFade);
  float alpha = max(minor, major) * fade;
  if (alpha < 0.004) discard;
  gl_FragColor = vec4(uColour, alpha);
  #include <colorspace_fragment>
}
`;
