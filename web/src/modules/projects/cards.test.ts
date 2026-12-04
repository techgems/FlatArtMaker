import { describe, expect, it, vi } from 'vitest';
import type { Settings } from '../engine';
import { createMemoryProjectStore } from './local-project-store';
import { RecentList } from './recent-list.svelte';
import { Thumbnails } from './thumbnails.svelte';
import { updatedAt } from './utils/updated-at';

const settings = { version: 1 } as unknown as Settings;
const image = new Blob([new Uint8Array([1, 2, 3])], { type: 'image/png' });

describe('project cards', () => {
  it('make one file URL per listed project, with its type, and free it when the project goes', async () => {
    const store = createMemoryProjectStore();
    const a = await store.create({
      applet: 'flat-art',
      name: 'a',
      image,
      settings,
      edits: { ops: [], position: 0 },
    });
    const b = await store.create({
      applet: 'flat-art',
      name: 'b',
      image,
      settings,
      edits: { ops: [], position: 0 },
    });
    expect((await store.image(a.id)).size).toBe(3);

    const revoke = vi.spyOn(URL, 'revokeObjectURL');
    const thumbnails = new Thumbnails(store);
    await thumbnails.sync(await store.list());
    const first = thumbnails.urls[a.id];
    expect(Object.keys(thumbnails.urls).sort()).toEqual([a.id, b.id].sort());
    expect(thumbnails.types[a.id]).toBe('image/png');

    await store.remove(b.id);
    await thumbnails.sync(await store.list());
    expect(Object.keys(thumbnails.urls)).toEqual([a.id]);
    expect(thumbnails.urls[a.id]).toBe(first);
    expect(Object.keys(thumbnails.types)).toEqual([a.id]);
    expect(revoke).toHaveBeenCalledOnce();
    thumbnails.dispose();
  });

  it('opens one ⋮ menu at a time, and Rename or Delete replaces it', () => {
    const list = new RecentList();
    list.toggleMenu('a');
    list.toggleMenu('b');
    expect(list.menuFor).toBe('b');
    list.toggleMenu('b');
    expect(list.menuFor).toBeNull();
    list.toggleMenu('a');
    list.startRename({ id: 'a', applet: 'flat-art', name: 'Lugia', createdAt: 0, updatedAt: 0 });
    expect([list.menuFor, list.renaming, list.draft]).toEqual([null, 'a', 'Lugia']);
    list.askDelete('a');
    expect([list.renaming, list.confirming]).toEqual([null, 'a']);
  });

  it('shows the last update as YYYY-MM-DD HH:MM', () => {
    expect(updatedAt(new Date(2026, 10, 5, 9, 7).getTime())).toBe('2026-11-05 09:07');
  });
});
