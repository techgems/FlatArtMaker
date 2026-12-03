import type {
  ColourPreview,
  EditLog,
  LoadedSvgInfo,
  MeshBuffers,
  Previews,
  Settings,
  Slicer,
} from './types';

/**
 * The UI's only way into the engine. It holds one open project: loading an
 * SVG starts a new one. Every call except `version` rejects until one is
 * loaded.
 *
 * Implementations: `createWorkerEngineClient` (WASM in a worker), and
 * `createFakeEngineClient` for tests. `engineClientContract` checks both.
 */
export interface EngineClient {
  version(): Promise<string>;
  /**
   * Starts over on an SVG file's bytes (SPEC "SVG input"): no edits, and
   * the default settings sized to 100 mm on the art's longest side, which
   * it returns. They set no colour count, so each detected colour (fills
   * that look the same count once) is its own output colour. Rejects an SVG
   * that can't be printed, saying why. `svg` may be transferred to the
   * engine, so don't use it afterwards.
   */
  loadSvg(svg: Uint8Array): Promise<LoadedSvgInfo>;
  /** Rejects settings out of range, leaving the current ones. */
  setSettings(settings: Settings): Promise<void>;
  /** Replaces the edit log. Operations that can't apply are listed in the report. */
  applyEdits(log: EditLog): Promise<void>;
  previews(): Promise<Previews>;
  /**
   * The colour stages only, for the colour editor: cheaper than
   * `previews`, since no border map is built.
   */
  colourPreview(): Promise<ColourPreview>;
  /**
   * The detected label map: one cell per source pixel, an index into
   * `Previews.mapped.detected.colours`, or `outside`. For the colour editor.
   */
  detectedLabels(): Promise<Uint16Array>;
  mesh(): Promise<MeshBuffers>;
  /** The 3MF, byte for byte what the CLI writes for the same input. */
  export3mf(slicer: Slicer, name: string): Promise<Uint8Array>;
  exportSvg(name: string): Promise<Uint8Array>;
  /**
   * The STEP file, root part named `name`. The first call also loads the
   * STEP module, which the main engine leaves out to stay small, so it can
   * take a moment longer: show progress while it runs.
   */
  exportStep(name: string): Promise<Uint8Array>;
  dispose(): void;
}
