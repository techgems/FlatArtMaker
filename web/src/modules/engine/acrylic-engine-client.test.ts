/// <reference types="node" />
import { existsSync, readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { acrylicEngineClientContract, blackAndWhiteSvg } from './acrylic-engine-client.contract';
import { createAcrylicEngineHost } from './acrylic-engine-host';
import { createFakeAcrylicEngineClient } from './fake-acrylic-engine-client';
import { createLazyAcrylicEngineClient } from './lazy-acrylic-engine-client';

acrylicEngineClientContract('fake', createFakeAcrylicEngineClient);

describe('the lazy acrylic client', () => {
  it('makes the real client on its first call, once', async () => {
    let made = 0;
    const client = createLazyAcrylicEngineClient(() => {
      made++;
      return createFakeAcrylicEngineClient();
    });
    expect(made).toBe(0);
    await client.loadSvg(blackAndWhiteSvg());
    await client.report();
    expect(made).toBe(1);
    client.dispose();
  });
});

// The real engine, in-process. It needs the generated packages (`npm run
// wasm` or `npm run wasm:dev`), so it is skipped on a checkout that hasn't
// built them.
const wasmFile = new URL(
  '../../generated/step-studio-wasm/step_studio_wasm_bg.wasm',
  import.meta.url,
);
const stepFile = new URL(
  '../../generated/step-studio-wasm-step/step_studio_wasm_step_bg.wasm',
  import.meta.url,
);

describe.skipIf(!existsSync(wasmFile) || !existsSync(stepFile))('the WASM acrylic engine', () => {
  acrylicEngineClientContract('WASM acrylic engine host', async () => {
    const wasm = await import('../../generated/step-studio-wasm/step_studio_wasm');
    await wasm.default({ module_or_path: readFileSync(wasmFile) });
    const host = createAcrylicEngineHost(
      Promise.resolve({ AcrylicEngine: wasm.AcrylicEngine, engineVersion: wasm.engineVersion }),
      async () => {
        const step = await import('../../generated/step-studio-wasm-step/step_studio_wasm_step');
        await step.default({ module_or_path: readFileSync(stepFile) });
        return { exportStep: step.exportStep };
      },
    );
    return { ...host, dispose: () => {} };
  });
});
