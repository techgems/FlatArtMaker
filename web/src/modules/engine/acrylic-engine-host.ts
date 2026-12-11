import type { AcrylicEngine } from '../../generated/step-studio-wasm/step_studio_wasm';
import type { AcrylicEngineClient } from './acrylic-engine-client';
import type { StepModule } from './engine-host';
import type {
  AcrylicReport,
  AcrylicSettings,
  ColourInventory,
  LoadedAcrylicSvg,
  MeshBuffers,
  Slicer,
} from './types';

/** The parts of the WASM package the acrylic host uses, once it is initialised. */
export interface AcrylicEngineModule {
  readonly AcrylicEngine: new () => AcrylicEngine;
  engineVersion(): string;
}

/** The engine side of `AcrylicEngineClient`: everything but `dispose`. */
export type AcrylicEngineHost = Omit<AcrylicEngineClient, 'dispose'>;

/**
 * Runs the WASM acrylic engine in the current thread, as `createEngineHost`
 * does flat art's. The worker exposes it through Comlink; tests call it
 * directly. `loadStep` is called on the first STEP export.
 */
export function createAcrylicEngineHost(
  module: Promise<AcrylicEngineModule>,
  loadStep: () => Promise<StepModule>,
): AcrylicEngineHost {
  let project: AcrylicEngine | null = null;
  let step: Promise<StepModule> | null = null;

  async function open(): Promise<AcrylicEngine> {
    await module;
    if (project === null) throw new Error('No SVG is loaded');
    return project;
  }

  return {
    async version(): Promise<string> {
      return (await module).engineVersion();
    },

    async loadSvg(svg: Uint8Array): Promise<LoadedAcrylicSvg> {
      const { AcrylicEngine } = await module;
      const next = new AcrylicEngine();
      try {
        const info = next.loadSvg(svg);
        project?.free();
        project = next;
        return info;
      } catch (cause) {
        next.free();
        throw cause;
      }
    },

    async setSettings(settings: AcrylicSettings): Promise<void> {
      (await open()).setSettings(settings);
    },

    async inventory(): Promise<ColourInventory> {
      return (await open()).inventory();
    },

    async detectedLabels(): Promise<Uint16Array> {
      return (await open()).detectedLabels();
    },

    async report(): Promise<AcrylicReport> {
      return (await open()).report();
    },

    async mesh(): Promise<MeshBuffers> {
      const engine = await open();
      const parts = engine.meshParts().map((part, i) => ({
        ...part,
        positions: engine.meshPositions(i),
        indices: engine.meshIndices(i),
      }));
      return { parts };
    },

    async export3mf(slicer: Slicer, name: string): Promise<Uint8Array> {
      return (await open()).export3mf(slicer, name);
    },

    async exportStep(name: string): Promise<Uint8Array> {
      const engine = await open();
      // A failed load isn't kept, so the next export tries again.
      step ??= loadStep().catch((cause: unknown) => {
        step = null;
        throw cause;
      });
      return (await step).exportStep(engine.vectorModel(), name);
    },
  };
}
