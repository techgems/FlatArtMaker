import * as Comlink from 'comlink';
import type { AcrylicEngineClient } from './acrylic-engine-client';
import type { AcrylicEngineWorkerApi } from './acrylic-engine.worker';
import { bufferOf } from './utils/transfer';

/** AcrylicEngineClient backed by the WASM engine running in a module worker of its own. */
export function createWorkerAcrylicEngineClient(): AcrylicEngineClient {
  const worker = new Worker(new URL('./acrylic-engine.worker.ts', import.meta.url), {
    type: 'module',
  });
  const remote = Comlink.wrap<AcrylicEngineWorkerApi>(worker);

  return {
    version: () => remote.version(),
    loadSvg: (svg) => remote.loadSvg(Comlink.transfer(svg, [bufferOf(svg)])),
    setSettings: (settings) => remote.setSettings(settings),
    inventory: () => remote.inventory(),
    detectedLabels: () => remote.detectedLabels(),
    report: () => remote.report(),
    mesh: () => remote.mesh(),
    export3mf: (slicer, name) => remote.export3mf(slicer, name),
    exportStep: (name) => remote.exportStep(name),
    dispose: () => {
      remote[Comlink.releaseProxy]();
      worker.terminate();
    },
  };
}
