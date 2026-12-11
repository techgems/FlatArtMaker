import * as Comlink from 'comlink';
import init, {
  AcrylicEngine,
  engineVersion,
} from '../../generated/step-studio-wasm/step_studio_wasm';
import { createAcrylicEngineHost } from './acrylic-engine-host';
import type { AcrylicSettings, Slicer } from './types';
import { bufferOf, meshBuffers } from './utils/transfer';

// The same `.wasm` as flat art's worker; only the acrylic class is used
// here. The STEP module is a separate chunk, fetched on the first STEP
// export.
const host = createAcrylicEngineHost(
  init().then(() => ({ AcrylicEngine, engineVersion })),
  async () => {
    const step = await import('../../generated/step-studio-wasm-step/step_studio_wasm_step');
    await step.default();
    return { exportStep: step.exportStep };
  },
);

// Results with big typed arrays hand their buffers over instead of copying.
const api = {
  version: () => host.version(),
  loadSvg: (svg: Uint8Array) => host.loadSvg(svg),
  setSettings: (settings: AcrylicSettings) => host.setSettings(settings),
  inventory: () => host.inventory(),
  async detectedLabels() {
    const labels = await host.detectedLabels();
    return Comlink.transfer(labels, [bufferOf(labels)]);
  },
  report: () => host.report(),
  async mesh() {
    const mesh = await host.mesh();
    return Comlink.transfer(mesh, meshBuffers(mesh));
  },
  async export3mf(slicer: Slicer, name: string) {
    const bytes = await host.export3mf(slicer, name);
    return Comlink.transfer(bytes, [bufferOf(bytes)]);
  },
  async exportStep(name: string) {
    const bytes = await host.exportStep(name);
    return Comlink.transfer(bytes, [bufferOf(bytes)]);
  },
};

export type AcrylicEngineWorkerApi = typeof api;

Comlink.expose(api);
