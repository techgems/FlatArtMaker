import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { createFakeEngineClient } from '../engine';
import type { RgbaPixels, Settings } from '../engine';
import { Session, type SessionWork } from './session.svelte';

/** Two opaque pixels, red and blue, whatever the file. */
function decode(): Promise<RgbaPixels> {
  return Promise.resolve({
    width: 2,
    height: 1,
    data: new Uint8Array([255, 0, 0, 255, 0, 0, 255, 255]),
  });
}

const file = new File([new Uint8Array([1])], 'jolteon.png', { type: 'image/png' });

/** An open session, with its background trace finished. */
async function opened(): Promise<Session> {
  const session = new Session(createFakeEngineClient(), { decode, delayMs: 100 });
  await session.open(file);
  await vi.runAllTimersAsync();
  return session;
}

function withHeight(settings: Settings | null, colourHeight: number): Settings {
  if (settings === null) throw new Error('no settings');
  return { ...settings, colourHeight };
}

describe('Session', () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => vi.useRealTimers());

  it('opens an image with its default settings and previews', async () => {
    const session = await opened();
    expect(session.phase).toBe('ready');
    expect(session.name).toBe('jolteon');
    expect(session.bounds).toEqual({ x: 0, y: 0, width: 2, height: 1 });
    expect(session.settings?.colourHeight).toBe(1);
    expect(session.previews?.mapped.palette.colours).toHaveLength(2);
    expect(session.svgUrl).not.toBeNull();
  });

  it('opens an SVG through the engine, without the image decoder', async () => {
    const client = createFakeEngineClient();
    const loadSvg = vi.spyOn(client, 'loadSvg');
    const decoder = vi.fn(decode);
    const session = new Session(client, { decode: decoder, delayMs: 100 });
    const svg = new File(
      [
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 4 2">' +
          '<rect width="2" height="2" fill="#ff0000"/><rect x="2" width="2" height="2" fill="#0000ff"/></svg>',
      ],
      'dragonite.svg',
      { type: 'image/svg+xml' },
    );
    await session.open(svg);
    await vi.runAllTimersAsync();
    expect(loadSvg).toHaveBeenCalledOnce();
    expect(decoder).not.toHaveBeenCalled();
    expect(session.source).toBe('svg');
    expect(session.settings?.advanced.outputColours).toBe(2);
    expect(session.previews?.mapped.palette.colours).toHaveLength(2);

    session.close();
    expect(session.source).toBe('image');
  });

  it('is ready once the image is in; the colours, then the outputs follow', async () => {
    const client = createFakeEngineClient();
    // The trace waits until the test lets it finish.
    const trace = client.previews.bind(client);
    let finishTrace = (): void => undefined;
    vi.spyOn(client, 'previews').mockImplementation(
      () => new Promise((resolve) => (finishTrace = () => resolve(trace()))),
    );
    const session = new Session(client, { decode, delayMs: 100 });
    await session.open(file);
    expect(session.phase).toBe('ready');
    expect(session.settings).not.toBeNull();
    expect(session.colours).toBeNull();
    expect(session.progress).toBe('colours');
    expect(session.pending('colours')).toBe(true);

    await vi.runAllTimersAsync();
    expect(session.colours?.mapped.palette.colours).toHaveLength(2);
    expect(session.progress).toBe('outputs');
    expect(session.pending('colours')).toBe(false);
    expect(session.pending('outputs')).toBe(true);
    expect(session.previews).toBeNull();

    finishTrace();
    await vi.runAllTimersAsync();
    expect(session.previews?.mapped).toBe(session.colours?.mapped);
    expect(session.svgUrl).not.toBeNull();
    expect(session.progress).toBe('idle');
  });

  it('drops the opening trace when a change comes first', async () => {
    const session = new Session(createFakeEngineClient(), { decode, delayMs: 100 });
    await session.open(file);
    session.update(withHeight(session.settings, 2));
    await vi.runAllTimersAsync();
    expect(session.settings?.colourHeight).toBe(2);
    expect(session.previews).not.toBeNull();
    expect(session.updating).toBe(false);
  });

  it('applies only the last of quick settings changes, after a pause', async () => {
    const session = await opened();
    const setSettings = vi.spyOn(session.client, 'setSettings');
    for (const height of [2, 3, 4]) session.update(withHeight(session.settings, height));

    expect(session.settings?.colourHeight).toBe(4);
    expect(session.updating).toBe(true);
    expect(setSettings).not.toHaveBeenCalled();

    await vi.runAllTimersAsync();
    expect(setSettings).toHaveBeenCalledOnce();
    expect(setSettings).toHaveBeenCalledWith(expect.objectContaining({ colourHeight: 4 }));
    expect(session.updating).toBe(false);
  });

  it('reports settings the engine rejects', async () => {
    const session = await opened();
    session.update(withHeight(session.settings, 0));
    await vi.runAllTimersAsync();
    expect(session.error).toMatch(/layer height/);
    expect(session.phase).toBe('ready');
  });

  it('fails with the reason when the image can’t be read', async () => {
    const session = new Session(createFakeEngineClient(), {
      decode: () => Promise.reject(new Error('not an image')),
    });
    await session.open(file);
    expect(session.phase).toBe('failed');
    expect(session.error).toBe('not an image');
  });

  it('reopens saved work: its settings and edits go to the engine', async () => {
    const client = createFakeEngineClient();
    const applyEdits = vi.spyOn(client, 'applyEdits');
    const session = new Session(client, { decode });
    await session.open(file);
    const saved = {
      settings: withHeight(session.settings, 2.5),
      edits: { ops: [{ op: 'rename' as const, id: 0, name: 'Red' }], position: 1 },
    };
    await session.open(file, saved);
    expect(session.settings?.colourHeight).toBe(2.5);
    expect(session.edits).toEqual(saved.edits);
    expect(applyEdits).toHaveBeenCalledWith(saved.edits);
    expect(session.error).toBeNull();
  });

  it('falls back to the defaults when saved settings are refused, and says so', async () => {
    const session = await opened();
    const saved = { settings: withHeight(session.settings, 0), edits: session.edits };
    await session.open(file, saved);
    expect(session.phase).toBe('ready');
    expect(session.settings?.colourHeight).toBe(1);
    expect(session.error).toMatch(/saved settings/);
  });

  it('reports every change, settings or edits, for autosave', async () => {
    const onchange = vi.fn<(work: SessionWork) => void>();
    const session = new Session(createFakeEngineClient(), { decode, delayMs: 100, onchange });
    await session.open(file);
    expect(onchange).not.toHaveBeenCalled();
    session.update(withHeight(session.settings, 2));
    session.applyEdits({ ops: [], position: 0 });
    expect(onchange).toHaveBeenCalledTimes(2);
    expect(onchange.mock.lastCall?.[0].settings.colourHeight).toBe(2);
  });

  it('closes back to the upload screen', async () => {
    const session = await opened();
    session.close();
    expect(session.phase).toBe('empty');
    expect(session.imageUrl).toBeNull();
    expect(session.settings).toBeNull();
  });
});
