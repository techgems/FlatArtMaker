import type { EngineClient } from './engine-client';

/**
 * An `EngineClient` that makes the real one, with `create`, on its first
 * call and keeps it after that. The engine (its worker and WASM) then loads
 * only once something uses it, so pages that don't stay light.
 */
export function createLazyEngineClient(create: () => EngineClient): EngineClient {
  let client: EngineClient | null = null;
  const engine = (): EngineClient => (client ??= create());
  return {
    version: () => engine().version(),
    loadSvg: (svg) => engine().loadSvg(svg),
    setSettings: (settings) => engine().setSettings(settings),
    applyEdits: (log) => engine().applyEdits(log),
    previews: () => engine().previews(),
    colourPreview: () => engine().colourPreview(),
    detectedLabels: () => engine().detectedLabels(),
    mesh: () => engine().mesh(),
    export3mf: (slicer, name) => engine().export3mf(slicer, name),
    exportSvg: (name) => engine().exportSvg(name),
    exportStep: (name) => engine().exportStep(name),
    dispose: () => {
      // Never made: nothing to dispose of.
      client?.dispose();
      client = null;
    },
  };
}
