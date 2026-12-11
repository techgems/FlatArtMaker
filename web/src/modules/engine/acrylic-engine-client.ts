import type {
  AcrylicReport,
  AcrylicSettings,
  ColourInventory,
  LoadedAcrylicSvg,
  MeshBuffers,
  Slicer,
} from './types';

/**
 * The acrylic applet's only way into the engine
 * (`specs/acrylic-flat-to-paint.md`). Like `EngineClient`, it holds one
 * open project: loading an SVG starts a new one, and every call except
 * `version` rejects until one is loaded. There is no edit log.
 *
 * Implementations: `createWorkerAcrylicEngineClient` (WASM in a worker),
 * and `createFakeAcrylicEngineClient` for tests.
 * `acrylicEngineClientContract` checks both.
 */
export interface AcrylicEngineClient {
  version(): Promise<string>;
  /**
   * Starts over on an SVG file's bytes ("From an SVG"): the defaults sized
   * to 100 mm on the art's longest side, and no colour roles chosen. Builds
   * nothing: the inventory's verdict says whether the user must choose
   * roles first. Rejects an SVG that can't be printed, or whose lines leave
   * a gap, saying why. `svg` may be transferred, so don't use it afterwards.
   */
  loadSvg(svg: Uint8Array): Promise<LoadedAcrylicSvg>;
  /** Rejects settings out of range, leaving the current ones. */
  setSettings(settings: AcrylicSettings): Promise<void>;
  /** The colours and their roles under the current settings, and the verdict. Builds nothing. */
  inventory(): Promise<ColourInventory>;
  /**
   * The detected label map: one cell per source pixel, an index into the
   * inventory's colours, or `outside`. For the pre-screen's picture.
   */
  detectedLabels(): Promise<Uint16Array>;
  /** Builds the model: its size, parts and colour warning. */
  report(): Promise<AcrylicReport>;
  /** The `Base` and `Lines` parts, for the 3D view. */
  mesh(): Promise<MeshBuffers>;
  /** The 3MF, byte for byte what the CLI writes for the same input. */
  export3mf(slicer: Slicer, name: string): Promise<Uint8Array>;
  /**
   * The STEP file, root part named `name`. The first call also loads the
   * STEP module, so it can take a moment longer.
   */
  exportStep(name: string): Promise<Uint8Array>;
  dispose(): void;
}
