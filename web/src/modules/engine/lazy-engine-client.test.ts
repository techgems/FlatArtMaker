import { describe, expect, it, vi } from 'vitest';
import { engineClientContract } from './engine-client.contract';
import { createFakeEngineClient } from './fake-engine-client';
import { createLazyEngineClient } from './lazy-engine-client';

engineClientContract('lazy, over the fake', () => createLazyEngineClient(createFakeEngineClient));

describe('createLazyEngineClient', () => {
  it('makes the engine on the first call only, and keeps it', async () => {
    const create = vi.fn(createFakeEngineClient);
    const client = createLazyEngineClient(create);
    expect(create).not.toHaveBeenCalled();
    await client.version();
    await client.version();
    expect(create).toHaveBeenCalledOnce();
  });

  it('disposes of nothing if the engine was never made', () => {
    const create = vi.fn(createFakeEngineClient);
    createLazyEngineClient(create).dispose();
    expect(create).not.toHaveBeenCalled();
  });

  it('disposes of the engine it made', async () => {
    const real = createFakeEngineClient();
    const dispose = vi.spyOn(real, 'dispose');
    const client = createLazyEngineClient(() => real);
    await client.version();
    client.dispose();
    expect(dispose).toHaveBeenCalledOnce();
  });
});
