import type { AcrylicEngineClient } from './acrylic-engine-client';

/**
 * An `AcrylicEngineClient` that makes the real one, with `create`, on its
 * first call and keeps it after that, as `createLazyEngineClient` does for
 * flat art: the acrylic worker and its WASM load only once the applet uses
 * them.
 */
export function createLazyAcrylicEngineClient(
  create: () => AcrylicEngineClient,
): AcrylicEngineClient {
  let client: AcrylicEngineClient | null = null;
  const engine = (): AcrylicEngineClient => (client ??= create());
  return {
    version: () => engine().version(),
    loadSvg: (svg) => engine().loadSvg(svg),
    setSettings: (settings) => engine().setSettings(settings),
    inventory: () => engine().inventory(),
    detectedLabels: () => engine().detectedLabels(),
    report: () => engine().report(),
    mesh: () => engine().mesh(),
    export3mf: (slicer, name) => engine().export3mf(slicer, name),
    exportStep: (name) => engine().exportStep(name),
    dispose: () => {
      // Never made: nothing to dispose of.
      client?.dispose();
      client = null;
    },
  };
}
