// The only file that imports three.js.
import {
  Box3,
  BufferAttribute,
  BufferGeometry,
  Color,
  DirectionalLight,
  Group,
  HemisphereLight,
  Mesh,
  MeshStandardMaterial,
  PerspectiveCamera,
  PlaneGeometry,
  SRGBColorSpace,
  Scene,
  ShaderMaterial,
  Vector2,
  Vector3,
  WebGLRenderer,
} from 'three';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';
import type { Rgb } from '../engine';
import type { DisplayMesh, MeshViewer, MeshViewerOptions } from './mesh-viewer';
import { gridCell } from './utils/grid-cell';
import { GRID_FRAGMENT, GRID_VERTEX } from './utils/grid-shader';
import { createIdlePan } from './utils/idle-pan';
import { swayAt } from './utils/sway';

/** Where the camera looks from, relative to the model: in front, above (z up). */
const VIEW_DIRECTION = new Vector3(0, -1, 1.1).normalize();

/** The camera's axis of rotation for the idle pan: up, the same as the orbit controls'. */
const UP = new Vector3(0, 0, 1);

/** How long the idle pan takes to go once around the model. */
const PAN_TURN_SECONDS = 60;

/** The grid fades out this many model widths from the model's centre. */
const GRID_FADE_MODEL_WIDTHS = 3;

function colour({ r, g, b }: Rgb): Color {
  return new Color().setRGB(r / 255, g / 255, b / 255, SRGBColorSpace);
}

/**
 * A three.js viewer with orbit controls and a floor grid. The canvas is
 * transparent, so the page's backdrop shows behind the model. It renders
 * only when something changes (the model, the camera or the size), and,
 * until the user touches it, once a frame while the camera drifts.
 */
export function createThreeMeshViewer(
  container: HTMLElement,
  { gridColour, idlePan, sway, interactive = true, onInteract }: MeshViewerOptions,
): MeshViewer {
  const renderer = new WebGLRenderer({ antialias: true, alpha: true });
  renderer.setPixelRatio(Math.min(window.devicePixelRatio, 2));
  renderer.domElement.style.display = 'block';
  container.append(renderer.domElement);

  const scene = new Scene();
  const sky = new HemisphereLight(0xffffff, 0x60606a, 1.6);
  sky.position.set(0, 0, 1);
  const sun = new DirectionalLight(0xffffff, 1.6);
  sun.position.set(0.6, -1, 1.4);
  const model = new Group();

  // The floor: a unit square on the model's lowest plane, scaled to size
  // in `placeGrid`. It lives in the scene, not in `model`, so it never
  // changes how the model is framed.
  const gridUniforms = {
    uColour: { value: new Color().setStyle(gridColour, SRGBColorSpace) },
    uCell: { value: 10 },
    uFade: { value: 1 },
    uCentre: { value: new Vector2() },
  };
  const gridMaterial = new ShaderMaterial({
    vertexShader: GRID_VERTEX,
    fragmentShader: GRID_FRAGMENT,
    uniforms: gridUniforms,
    transparent: true,
    depthWrite: false,
  });
  const grid = new Mesh(new PlaneGeometry(1, 1), gridMaterial);
  grid.visible = false;
  scene.add(sky, sun, grid, model);

  const camera = new PerspectiveCamera(35, 1, 0.1, 10_000);
  camera.up.set(0, 0, 1);
  const controls = new OrbitControls(camera, renderer.domElement);
  if (!interactive) {
    // Let go of the canvas entirely: no listeners, and `touch-action` back
    // to the page's, so a touch over the view scrolls the page as usual.
    // `controls.target` is still the point the camera looks at.
    controls.disconnect();
    controls.enabled = false;
    renderer.domElement.style.touchAction = '';
  }

  let meshes: Mesh<BufferGeometry, MeshStandardMaterial>[] = [];
  let fitted = false;

  const render = (): void => renderer.render(scene, camera);
  controls.addEventListener('change', render);

  // --- Idle pan -------------------------------------------------------
  const pan = createIdlePan({ enabled: idlePan, turnSeconds: PAN_TURN_SECONDS });
  const offset = new Vector3();
  /** Where the camera sat when the model was framed: the sway's centre. */
  const restingOffset = new Vector3();
  const sideways = new Vector3();
  let swayFrom: number | null = null;
  let frame = 0;
  let interacted = false;
  let onScreen = true;

  /**
   * Swings the camera gently either side of the framed view. The angles
   * are absolute, so a late or dropped frame can't make it drift.
   */
  function swayFrame(now: number, options: NonNullable<MeshViewerOptions['sway']>): void {
    swayFrom ??= now;
    const { azimuth, elevation } = swayAt(now - swayFrom, options);
    offset.copy(restingOffset).applyAxisAngle(UP, azimuth);
    sideways.crossVectors(offset, UP).normalize();
    camera.position.copy(controls.target).add(offset.applyAxisAngle(sideways, elevation));
    camera.lookAt(controls.target);
    render();
  }

  /** Turns the camera about the model's centre; the controls' `change` renders it. */
  function orbitFrame(now: number): void {
    const angle = pan.step(now);
    if (angle === 0) return;
    offset.copy(camera.position).sub(controls.target).applyAxisAngle(UP, angle);
    camera.position.copy(controls.target).add(offset);
    controls.update();
  }

  function motionFrame(now: number): void {
    frame = 0;
    if (sway === undefined) orbitFrame(now);
    else swayFrame(now, sway);
    schedulePan();
  }

  /** Runs the pan loop only while there is something to pan and someone to see it. */
  function schedulePan(): void {
    const running = pan.active && fitted && onScreen && !document.hidden;
    if (running && frame === 0) {
      frame = requestAnimationFrame(motionFrame);
    } else if (!running && frame !== 0) {
      cancelAnimationFrame(frame);
      frame = 0;
      pan.pause();
    }
  }

  // The first drag, scroll or touch ends the pan for good and tells the page.
  const onStart = (): void => {
    if (interacted) return;
    interacted = true;
    pan.stop();
    schedulePan();
    onInteract?.();
  };
  controls.addEventListener('start', onStart);

  const visibility = new IntersectionObserver((entries) => {
    onScreen = entries.at(-1)?.isIntersecting ?? true;
    schedulePan();
  });
  visibility.observe(container);
  document.addEventListener('visibilitychange', schedulePan);

  const resize = (): void => {
    const { clientWidth: width, clientHeight: height } = container;
    if (width === 0 || height === 0) return;
    renderer.setSize(width, height);
    camera.aspect = width / height;
    camera.updateProjectionMatrix();
    render();
  };
  const observer = new ResizeObserver(resize);
  observer.observe(container);

  function clear(): void {
    for (const mesh of meshes) {
      mesh.geometry.dispose();
      mesh.material.dispose();
    }
    model.clear();
    meshes = [];
  }

  /** Frames the whole model, seen from the front and above. */
  function fit(): void {
    const box = new Box3().setFromObject(model);
    const centre = box.getCenter(new Vector3());
    const radius = box.getSize(new Vector3()).length() / 2;
    const distance = radius / Math.sin((camera.fov * Math.PI) / 360);
    camera.position.copy(centre).addScaledVector(VIEW_DIRECTION, distance);
    camera.near = distance / 100;
    camera.far = distance * 10;
    camera.updateProjectionMatrix();
    controls.target.copy(centre);
    controls.update();
    restingOffset.copy(camera.position).sub(controls.target);
  }

  /** Lays the grid under the model: round cells, fading out beyond the model. */
  function placeGrid(): void {
    const box = new Box3().setFromObject(model);
    const size = box.getSize(new Vector3());
    const width = Math.max(size.x, size.y);
    if (!(width > 0)) return;
    const centre = box.getCenter(new Vector3());
    const fade = width * GRID_FADE_MODEL_WIDTHS;
    // A hair below the model's base, so the two never fight over the same depth.
    grid.position.set(centre.x, centre.y, box.min.z - width * 0.001);
    grid.scale.set(fade * 2, fade * 2, 1);
    gridUniforms.uCell.value = gridCell(width);
    gridUniforms.uFade.value = fade;
    gridUniforms.uCentre.value.set(centre.x, centre.y);
    grid.visible = true;
  }

  return {
    show(mesh: DisplayMesh): void {
      clear();
      for (const part of mesh.parts) {
        const geometry = new BufferGeometry();
        geometry.setAttribute('position', new BufferAttribute(part.positions, 3));
        geometry.setIndex(new BufferAttribute(part.indices, 1));
        // Flat shading takes each triangle's own normal, so the walls and
        // tops stay crisp without normals from the engine.
        const material = new MeshStandardMaterial({
          color: colour(part.display),
          flatShading: true,
          roughness: 0.85,
        });
        const shape = new Mesh(geometry, material);
        meshes.push(shape);
        model.add(shape);
      }
      if (meshes.length > 0) placeGrid();
      if (!fitted && meshes.length > 0) {
        fit();
        fitted = true;
        schedulePan();
      }
      resize();
      render();
    },

    dispose(): void {
      if (frame !== 0) cancelAnimationFrame(frame);
      frame = 0;
      pan.stop();
      document.removeEventListener('visibilitychange', schedulePan);
      visibility.disconnect();
      observer.disconnect();
      controls.removeEventListener('change', render);
      controls.removeEventListener('start', onStart);
      controls.dispose();
      clear();
      grid.geometry.dispose();
      gridMaterial.dispose();
      renderer.dispose();
      renderer.forceContextLoss();
      renderer.domElement.remove();
    },
  };
}
