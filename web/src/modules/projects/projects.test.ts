import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { EditLog, Settings } from '../engine';
import {
  MemoryStorage,
  createLocalProjectStore,
  createMemoryProjectStore,
} from './local-project-store';
import {
  ProjectNotFoundError,
  StorageFullError,
  type ProjectWork,
  type SavedProject,
} from './project-store';
import { Projects, type LoadResult } from './projects.svelte';
import { memoryImageStore } from './utils/image-store';
import { isSupportedOriginal, originalFileName } from './utils/original';
import { migrate } from './utils/record';

function settings(colourHeight = 1): Settings {
  return {
    version: 2,
    colourHeight,
    baseHeight: undefined,
    scale: 0.25,
    advanced: { outputColours: 5, curveTolerance: 0.01, fillBaseHoles: false },
  };
}

/** A mapping, a painted area and a rename, with the last one undone. */
const edits: EditLog = {
  ops: [
    { op: 'map', detected: { l: 0.5, a: 0.1, b: -0.1 }, output: 2 },
    { op: 'paintRegion', at: { x: 120.5, y: 33 }, colour: 1 },
    { op: 'rename', id: 2, name: 'Sky' },
  ],
  position: 2,
};

const FLAT_ART = 'flat-art';

/** The project a load opened, if it opened one. */
function opened(result: LoadResult): SavedProject | undefined {
  return result.kind === 'opened' ? result.project : undefined;
}

/** A flat-art project's colour height. */
const colourHeight = (project: SavedProject): number => (project.settings as Settings).colourHeight;

const work = (colourHeight = 1): ProjectWork => ({ settings: settings(colourHeight), edits });
const image = new Blob(['<svg xmlns="http://www.w3.org/2000/svg"/>'], { type: 'image/svg+xml' });
/** An original from before flat art took SVGs only. */
const png = new Blob([new Uint8Array([137, 80, 78, 71])], { type: 'image/png' });

describe('project store', () => {
  it('loads exactly the settings and edits it saved, with the image', async () => {
    const store = createMemoryProjectStore();
    const { id } = await store.create({
      applet: FLAT_ART,
      name: 'dragonite.svg',
      image,
      ...work(),
    });
    await store.save(id, work(2.5));
    const loaded = await store.load(id);
    expect(loaded.settings).toEqual(settings(2.5));
    expect(loaded.edits).toEqual(edits);
    expect(loaded.name).toBe('dragonite.svg');
    expect(loaded.image.type).toBe('image/svg+xml');
    expect(loaded.image.size).toBe(image.size);
  });

  it('lists the most recently changed first, and renames and deletes', async () => {
    let time = 0;
    const store = createMemoryProjectStore({ now: () => ++time });
    const a = await store.create({ applet: FLAT_ART, name: 'a', image, ...work() });
    const b = await store.create({ applet: FLAT_ART, name: 'b', image, ...work() });
    expect((await store.list()).map((p) => p.name)).toEqual(['b', 'a']);
    await store.save(a.id, work(3));
    await store.rename(b.id, 'b2');
    expect((await store.list()).map((p) => p.name)).toEqual(['a', 'b2']);
    await store.remove(a.id);
    expect((await store.list()).map((p) => p.name)).toEqual(['b2']);
    await expect(store.load(a.id)).rejects.toThrow(/no longer exists/);
  });

  it('lists a project saved before projects named their applet as flat art’s, and opens it', async () => {
    const storage = new MemoryStorage();
    const store = createMemoryProjectStore({ storage });
    const { id } = await store.create({ applet: FLAT_ART, name: 'old.svg', image, ...work() });
    // Write the list entry and the record as task 28's app left them.
    const legacy = { id, name: 'old.svg', createdAt: 1, updatedAt: 2 };
    storage.setItem('flatart:projects', JSON.stringify([legacy]));
    storage.setItem(
      `flatart:project:${id}`,
      JSON.stringify({ ...legacy, schemaVersion: 2, ...work() }),
    );
    expect(await store.list()).toEqual([{ ...legacy, applet: 'flat-art' }]);
    expect((await store.load(id)).applet).toBe('flat-art');
  });

  it('rejects a project that isn’t stored with ProjectNotFoundError', async () => {
    await expect(createMemoryProjectStore().load('nope')).rejects.toBeInstanceOf(
      ProjectNotFoundError,
    );
  });

  it('turns a full quota into StorageFullError and leaves nothing half-made', async () => {
    const storage = new MemoryStorage();
    const images = memoryImageStore();
    const store = createLocalProjectStore({ storage, images, newId: () => 'p1' });
    storage.full = true;
    await expect(
      store.create({ applet: FLAT_ART, name: 'a', image, ...work() }),
    ).rejects.toBeInstanceOf(StorageFullError);
    expect(await images.get('p1')).toBeUndefined();
    storage.full = false;
    expect(await store.list()).toEqual([]);
  });
});

describe('project records', () => {
  const v1 = {
    schemaVersion: 1,
    id: 'p1',
    name: 'old',
    createdAt: 1,
    updatedAt: 2,
    settings: settings(),
    edits,
  };

  it('reads a project of the current version as it was saved', () => {
    const named = { ...v1, applet: 'flat-art' };
    expect(migrate(named, {}, 1)).toEqual(named);
    const v3 = { ...v1, schemaVersion: 3, applet: 'other' };
    expect(migrate(v3)).toEqual(v3);
  });

  it('moves version 1 added colours (IDs from 16) to the new range', () => {
    const added = 0x8000;
    const old: EditLog = {
      ops: [
        { op: 'addOutput', id: 16, display: { r: 1, g: 2, b: 3 } },
        { op: 'addOutput', id: 17, display: { r: 4, g: 5, b: 6 } },
        { op: 'map', detected: { l: 0.5, a: 0, b: 0 }, output: 16 },
        { op: 'paintRegion', at: { x: 1, y: 2 }, colour: 17 },
        { op: 'changeOutputColour', id: 16, display: { r: 9, g: 9, b: 9 } },
        { op: 'rename', id: 17, name: 'Pink' },
        { op: 'setBase', id: 16 },
        { op: 'setBase', id: undefined },
        { op: 'reorder', order: [17, 0, 16, 1] },
        { op: 'deleteOutput', id: 17, reassign_to: 3 },
        { op: 'deleteOutput', id: 2, reassign_to: 16 },
        { op: 'rename', id: 15, name: 'Black' },
        { op: 'resetMapping', clear_paint: false },
      ],
      position: 12,
    };
    const migrated = migrate({ ...v1, edits: old });
    expect(migrated.schemaVersion).toBe(3);
    expect(migrated.edits).toEqual({
      ops: [
        { op: 'addOutput', id: added, display: { r: 1, g: 2, b: 3 } },
        { op: 'addOutput', id: added + 1, display: { r: 4, g: 5, b: 6 } },
        { op: 'map', detected: { l: 0.5, a: 0, b: 0 }, output: added },
        { op: 'paintRegion', at: { x: 1, y: 2 }, colour: added + 1 },
        { op: 'changeOutputColour', id: added, display: { r: 9, g: 9, b: 9 } },
        { op: 'rename', id: added + 1, name: 'Pink' },
        { op: 'setBase', id: added },
        { op: 'setBase', id: undefined },
        { op: 'reorder', order: [added + 1, 0, added, 1] },
        { op: 'deleteOutput', id: added + 1, reassign_to: 3 },
        { op: 'deleteOutput', id: 2, reassign_to: added },
        { op: 'rename', id: 15, name: 'Black' },
        { op: 'resetMapping', clear_paint: false },
      ],
      position: 12,
    });
  });

  it('migrates a version 1 project through each step in turn', () => {
    const steps = {
      1: (r: Record<string, unknown>) => ({ ...r, name: `${String(r.name)} (v2)` }),
      2: (r: Record<string, unknown>) => ({ ...r, name: `${String(r.name)} (v3)`, applet: 'a' }),
    };
    const migrated = migrate(v1, steps, 3);
    expect(migrated.schemaVersion).toBe(3);
    expect(migrated.name).toBe('old (v2) (v3)');
    expect(migrated.settings).toEqual(v1.settings);
  });

  it('gives a project saved before projects named their applet to flat art', () => {
    const v2 = { ...v1, schemaVersion: 2 };
    expect(migrate(v2)).toEqual({ ...v1, schemaVersion: 3, applet: 'flat-art' });
    expect(migrate(v1)).toMatchObject({ schemaVersion: 3, applet: 'flat-art' });
  });

  it('refuses a current project that names no applet', () => {
    expect(() => migrate({ ...v1, schemaVersion: 3 })).toThrow(/incomplete/);
  });

  it('refuses a project from a newer app, or with a missing step', () => {
    expect(() => migrate({ ...v1, schemaVersion: 9 })).toThrow(/newer version/);
    expect(() => migrate(v1, {}, 2)).toThrow(/No migration from project version 1/);
    expect(() => migrate({ hello: 1 })).toThrow(/isn’t a saved project/);
  });
});

describe('Projects', () => {
  beforeEach(() => vi.useFakeTimers());
  afterEach(() => vi.useRealTimers());

  it('saves once, about 500 ms after the last change', async () => {
    const store = createMemoryProjectStore();
    const save = vi.spyOn(store, 'save');
    const projects = new Projects(store, FLAT_ART);
    await projects.create('dragonite.svg', image, work());
    for (const height of [2, 3, 4]) projects.changed(work(height));
    await vi.advanceTimersByTimeAsync(499);
    expect(save).not.toHaveBeenCalled();
    await vi.advanceTimersByTimeAsync(1);
    expect(save).toHaveBeenCalledOnce();
    const id = projects.currentId ?? '';
    expect(colourHeight(await store.load(id))).toBe(4);
  });

  it('when storage is full, says so, keeps the work, and saves once space is freed', async () => {
    const storage = new MemoryStorage();
    const store = createMemoryProjectStore({ storage });
    const projects = new Projects(store, FLAT_ART);
    await projects.create('old.svg', image, work());
    const old = projects.currentId ?? '';
    await projects.create('dragonite.svg', image, work());
    const current = projects.currentId ?? '';

    storage.full = true;
    projects.changed(work(7));
    await vi.runAllTimersAsync();
    expect(projects.notice).toBe('full');
    expect(projects.error).toBeNull();
    expect(projects.currentId).toBe(current);

    storage.full = false;
    await projects.remove(old);
    expect(projects.notice).toBeNull();
    expect(colourHeight(await store.load(current))).toBe(7);
    expect(projects.recent.map((p) => p.name)).toEqual(['dragonite.svg']);
  });

  it('when storage is unavailable, says so and carries on without saving', async () => {
    const projects = new Projects(createMemoryProjectStore({ available: false }), FLAT_ART);
    expect(projects.notice).toBe('unavailable');
    await projects.create('dragonite.svg', image, work());
    projects.changed(work(2));
    await vi.runAllTimersAsync();
    await projects.refresh();
    expect(projects.currentId).toBeNull();
    expect(projects.recent).toEqual([]);
    expect(projects.error).toBeNull();
  });

  it('keeps a project made from an image listed, but won’t open it, and says so', async () => {
    const store = createMemoryProjectStore();
    const old = await store.create({
      applet: FLAT_ART,
      name: 'jolteon.png',
      image: png,
      ...work(),
    });
    const svg = await store.create({ applet: FLAT_ART, name: 'dragonite.svg', image, ...work() });
    const projects = new Projects(store, FLAT_ART);
    await projects.refresh();
    expect(projects.recent.map((p) => p.id).sort()).toEqual([old.id, svg.id].sort());
    expect(projects.isSupported(old.id)).toBe(false);
    expect(projects.isSupported(svg.id)).toBe(true);

    expect(await projects.load(old.id)).toEqual({ kind: 'failed' });
    expect(projects.unsupported).toBe(old.id);
    expect(projects.error).toBeNull();
    projects.dismissUnsupported();
    expect(projects.unsupported).toBeNull();

    expect(opened(await projects.load(svg.id))?.name).toBe('dragonite.svg');
    expect(projects.unsupported).toBeNull();
    await projects.remove(old.id);
    expect(projects.recent.map((p) => p.id)).toEqual([svg.id]);
  });

  it('lists, creates and opens only its own applet’s projects', async () => {
    const store = createMemoryProjectStore();
    const other = await store.create({ applet: 'other', name: 'theirs.svg', image, ...work() });
    const projects = new Projects(store, FLAT_ART);
    await projects.create('mine.svg', image, work());
    expect(projects.recent.map((p) => p.name)).toEqual(['mine.svg']);
    expect((await store.list()).find((p) => p.name === 'mine.svg')?.applet).toBe(FLAT_ART);

    // Opened under the wrong applet, it says whose it is, and nothing fails.
    expect(await projects.load(other.id)).toEqual({ kind: 'elsewhere', applet: 'other' });
    expect(projects.error).toBeNull();
  });

  it('reports a missing project as missing, not as a failure', async () => {
    const projects = new Projects(createMemoryProjectStore(), FLAT_ART);
    expect(await projects.load('deleted')).toEqual({ kind: 'missing' });
    expect(projects.error).toBeNull();
  });

  it('hands saved settings from before the SVG-only change back unchanged, for the engine to migrate', async () => {
    const store = createMemoryProjectStore();
    const v1 = {
      ...settings(),
      version: 1,
      retiredSetting: 0.4,
      advanced: {
        retiredCount: 20,
        outputColours: 5,
        curveTolerance: 0.01,
        fillBaseHoles: false,
      },
    } as unknown as Settings;
    const { id } = await store.create({
      applet: FLAT_ART,
      name: 'old.svg',
      image,
      settings: v1,
      edits,
    });
    expect(opened(await new Projects(store, FLAT_ART).load(id))?.settings).toEqual(v1);
  });
});

describe('original files', () => {
  it('opens SVGs, typed or not, and no images', () => {
    expect(isSupportedOriginal('image/svg+xml')).toBe(true);
    expect(isSupportedOriginal('')).toBe(true);
    expect(['image/png', 'image/jpeg', 'image/webp'].some(isSupportedOriginal)).toBe(false);
  });

  it('downloads under the project’s name, adding an extension only when it has none', () => {
    expect(originalFileName('jolteon.png', 'image/png')).toBe('jolteon.png');
    expect(originalFileName('Jolteon', 'image/jpeg')).toBe('Jolteon.jpg');
    expect(originalFileName('Jolteon', 'application/octet-stream')).toBe('Jolteon');
  });
});

describe('acrylic projects', () => {
  const ACRYLIC = 'acrylic-flat-to-paint';
  /** Acrylic's work: settings with the colour roles, and no edit log. */
  const acrylic = {
    settings: {
      version: 1,
      lineHeight: 1.2,
      baseHeight: 2,
      scale: 0.1,
      fillBaseHoles: false,
      curveTolerance: 0.02,
      roles: [{ colour: { l: 0.4, a: 0.1, b: -0.2 }, role: 'lines' }],
    },
  };

  it('keeps the settings and roles, with no edit log', async () => {
    const store = createMemoryProjectStore();
    const projects = new Projects<typeof acrylic>(store, ACRYLIC);
    await projects.create('frame.svg', image, acrylic);
    const id = projects.currentId ?? '';
    const loaded = opened(await projects.load(id));
    expect(loaded?.settings).toEqual(acrylic.settings);
    expect(loaded).not.toHaveProperty('edits');
  });

  it('saves changed settings', async () => {
    const store = createMemoryProjectStore();
    const projects = new Projects<typeof acrylic>(store, ACRYLIC, { delayMs: 0 });
    await projects.create('frame.svg', image, acrylic);
    const id = projects.currentId ?? '';
    const changed = { settings: { ...acrylic.settings, baseHeight: 5 } };
    projects.changed(changed);
    await projects.flush();
    expect((await store.load(id)).settings).toEqual(changed.settings);
  });

  it('lists only its own projects, and flat art lists only its own', async () => {
    const store = createMemoryProjectStore();
    const flatArt = new Projects(store, FLAT_ART);
    await flatArt.create('flat.svg', image, work());
    const acrylics = new Projects(store, ACRYLIC);
    await acrylics.create('frame.svg', image, acrylic);
    await Promise.all([flatArt.refresh(), acrylics.refresh()]);
    expect(flatArt.recent.map((p) => p.name)).toEqual(['flat.svg']);
    expect(acrylics.recent.map((p) => p.name)).toEqual(['frame.svg']);
  });

  it('sends a flat-art project to flat art', async () => {
    const store = createMemoryProjectStore();
    const flatArt = new Projects(store, FLAT_ART);
    await flatArt.create('flat.svg', image, work());
    const id = flatArt.currentId ?? '';
    expect(await new Projects(store, ACRYLIC).load(id)).toEqual({
      kind: 'elsewhere',
      applet: FLAT_ART,
    });
  });
});
