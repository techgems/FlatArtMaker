import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { createFakeEngineClient } from '../engine';
import type { ColourPreview, EditLog, EditOp, EngineClient, Settings } from '../engine';
import { ColourEditor, type EditorSource } from './editor.svelte';

/** Red, green and blue pixels: three output colours in the fake engine. */
const pixels = {
  width: 3,
  height: 1,
  data: new Uint8Array([255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255]),
};

const savedEdit: EditOp = { op: 'rename', id: 0, name: 'Cherry' };

interface FakeSession extends EditorSource {
  settings: Settings;
  edits: EditLog;
  colours: ColourPreview;
}

interface Fixture {
  source: FakeSession;
  client: EngineClient;
  update: ReturnType<typeof vi.fn<(s: Settings) => void>>;
  applyEdits: ReturnType<typeof vi.fn<(e: EditLog) => void>>;
}

async function session(): Promise<Fixture> {
  const client = createFakeEngineClient();
  const { settings } = await client.loadImage(pixels);
  const edits: EditLog = { ops: [savedEdit], position: 1 };
  await client.applyEdits(edits);
  const update = vi.fn<(s: Settings) => void>((s) => (source.settings = s));
  const applyEdits = vi.fn<(e: EditLog) => void>((e) => (source.edits = e));
  const source: FakeSession = {
    client,
    source: 'image',
    settings,
    edits,
    colours: await client.colourPreview(),
    update,
    applyEdits,
  };
  return { source, client, update, applyEdits };
}

const rename = (name: string): EditOp => ({ op: 'rename', id: 1, name });

describe('ColourEditor', () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => vi.useRealTimers());

  it('edits a draft copy, previewed by the engine, leaving the session alone', async () => {
    const { source, client } = await session();
    const applyEdits = vi.spyOn(client, 'applyEdits');
    const editor = new ColourEditor(source);
    editor.open();
    editor.apply(rename('Leaf'));
    await vi.runAllTimersAsync();

    expect(editor.draft.ops).toEqual([savedEdit, rename('Leaf')]);
    expect(source.edits.ops).toEqual([savedEdit]);
    expect(applyEdits).toHaveBeenLastCalledWith(editor.draft);
    expect(editor.detected).toHaveLength(3);
  });

  it('Confirm hands the draft, and a changed colour count, to the session', async () => {
    const { source, update, applyEdits } = await session();
    const editor = new ColourEditor(source);
    editor.open();
    editor.apply(rename('Leaf'));
    editor.setCount(3);
    editor.confirm();

    expect(editor.isOpen).toBe(false);
    expect(applyEdits).toHaveBeenCalledWith({
      ops: [savedEdit, rename('Leaf')],
      position: 2,
    });
    expect(update.mock.lastCall?.[0].advanced.outputColours).toBe(3);
  });

  it('tells the app once Confirm has handed the draft over', async () => {
    const { source } = await session();
    const onconfirm = vi.fn();
    const editor = new ColourEditor(source, { onconfirm });
    editor.open();
    await editor.cancel();
    expect(onconfirm).not.toHaveBeenCalled();
    editor.open();
    editor.confirm();
    expect(onconfirm).toHaveBeenCalledOnce();
  });

  it('Cancel throws the draft away and puts the engine back', async () => {
    const { source, client, update, applyEdits: commit } = await session();
    const setSettings = vi.spyOn(client, 'setSettings');
    const applyEdits = vi.spyOn(client, 'applyEdits');
    const editor = new ColourEditor(source);
    editor.open();
    editor.apply(rename('Leaf'));
    editor.setCount(2);
    await vi.runAllTimersAsync();

    await editor.cancel();
    expect(editor.isOpen).toBe(false);
    expect(commit).not.toHaveBeenCalled();
    expect(update).not.toHaveBeenCalled();
    expect(setSettings).toHaveBeenLastCalledWith(source.settings);
    expect(applyEdits).toHaveBeenLastCalledWith(source.edits);

    // Reopening starts again from the session's work.
    editor.open();
    expect(editor.draft).toEqual(source.edits);
    expect(editor.count).toBe(source.settings.advanced.outputColours);
  });

  it('undoes and redoes within the draft, and a new edit drops what could be redone', async () => {
    const { source } = await session();
    const editor = new ColourEditor(source);
    editor.open();
    editor.apply(rename('A'));
    editor.apply(rename('B'));
    expect(editor.canRedo).toBe(false);

    editor.undo();
    editor.undo();
    expect(editor.draft.position).toBe(1);
    expect(editor.canRedo).toBe(true);
    // The session's own edit can be undone in the editor too.
    editor.undo();
    expect(editor.draft.position).toBe(0);
    expect(editor.canUndo).toBe(false);

    editor.redo();
    editor.redo();
    expect(editor.draft.position).toBe(2);
    editor.apply(rename('C'));
    expect(editor.draft.ops).toEqual([savedEdit, rename('A'), rename('C')]);
    expect(editor.canRedo).toBe(false);

    editor.confirm();
    expect(source.edits.position).toBe(3);
  });

  it('shows a paint at once, before the engine answers', async () => {
    const { source, client } = await session();
    const colourPreview = vi.spyOn(client, 'colourPreview');
    const editor = new ColourEditor(source);
    editor.open();
    await vi.runAllTimersAsync();
    colourPreview.mockClear();

    // Pixel 0 is red (colour 0); paint it with blue (colour 2).
    editor.paint({ x: 0, y: 0 }, 2);
    expect(editor.preview?.mapped.labels[0]).toBe(2);
    expect(colourPreview).not.toHaveBeenCalled();
    expect(editor.paintColour).toBe(2);
    expect(editor.menu).toBeNull();

    await vi.runAllTimersAsync();
    expect(colourPreview).toHaveBeenCalledOnce();
  });

  it('drops an engine answer for an older draft', async () => {
    const { source, client } = await session();
    const editor = new ColourEditor(source);
    editor.open();
    await vi.runAllTimersAsync();
    // The engine is slow to answer for the first paint...
    let answer: () => void = () => undefined;
    const real = client.colourPreview.bind(client);
    vi.spyOn(client, 'colourPreview').mockImplementationOnce(
      () => new Promise((resolve) => (answer = () => resolve(real()))),
    );
    editor.paint({ x: 0, y: 0 }, 2);
    await vi.advanceTimersByTimeAsync(200);
    // ...and a second edit lands meanwhile.
    editor.paint({ x: 1, y: 0 }, 2);
    answer();
    await vi.advanceTimersByTimeAsync(0);
    expect(editor.preview?.mapped.labels[1]).toBe(2);
    await vi.runAllTimersAsync();
  });

  it('never traces while editing: no full previews until Confirm', async () => {
    const { source, client } = await session();
    const previews = vi.spyOn(client, 'previews');
    const editor = new ColourEditor(source);
    editor.open();
    editor.paint({ x: 0, y: 0 }, 1);
    editor.setCount(2);
    await vi.runAllTimersAsync();
    expect(previews).not.toHaveBeenCalled();
  });

  it('adds colours with fresh IDs, up to 16', async () => {
    const { source } = await session();
    const editor = new ColourEditor(source);
    editor.open();
    expect(editor.addColour({ r: 1, g: 2, b: 3 })).toBe(0x8000);
    expect(editor.addColour({ r: 1, g: 2, b: 3 })).toBe(0x8001);
    await vi.runAllTimersAsync();
    // The fake doesn't apply addOutput, so fill the palette by hand.
    const colours = Array.from({ length: 16 }, (_, id) => ({
      id,
      name: `C${id}`,
      display: { r: 0, g: 0, b: 0 },
    }));
    if (editor.preview) {
      editor.preview = {
        ...editor.preview,
        mapped: { ...editor.preview.mapped, palette: { colours, base: 0 } },
      };
    }
    expect(editor.atLimit).toBe(true);
    expect(editor.addColour({ r: 1, g: 2, b: 3 })).toBeNull();
  });

  it('has no colour limit for an SVG', async () => {
    const { source } = await session();
    const editor = new ColourEditor({ ...source, source: 'svg' });
    editor.open();
    await vi.runAllTimersAsync();
    const colours = Array.from({ length: 20 }, (_, id) => ({
      id,
      name: `C${id}`,
      display: { r: 0, g: 0, b: 0 },
    }));
    if (editor.preview) {
      editor.preview = {
        ...editor.preview,
        mapped: { ...editor.preview.mapped, palette: { colours, base: 0 } },
      };
    }
    expect(editor.limited).toBe(false);
    expect(editor.atLimit).toBe(false);
    expect(editor.addColour({ r: 1, g: 2, b: 3 })).toBe(0x8000);
  });

  it('Esc closes an open colour popover before the editor', async () => {
    const { source } = await session();
    const editor = new ColourEditor(source);
    editor.open();
    editor.selected = 1;
    expect(editor.leaveTool()).toBe(true);
    expect(editor.selected).toBeNull();
    expect(editor.leaveTool()).toBe(false);
  });
});
