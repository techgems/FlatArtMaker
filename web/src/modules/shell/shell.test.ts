import { describe, expect, it } from 'vitest';
import { APPLETS } from '../applets';
import {
  readSidebarOpen,
  writeSidebarOpen,
  type PreferenceStorage,
} from './utils/sidebar-preference';
import { documentTitle, pageTitle } from './utils/titles';

describe('titles', () => {
  it('names home StepStudio, and every other page with the app after it', () => {
    expect(documentTitle({ kind: 'home' }, APPLETS)).toBe('StepStudio');
    expect(pageTitle({ kind: 'home' }, APPLETS)).toBe('StepStudio');
    const project = { kind: 'applet', appletId: 'flat-art', projectId: 'p1' } as const;
    expect(pageTitle(project, APPLETS)).toBe('Flat art');
    expect(documentTitle(project, APPLETS)).toBe('Flat art · StepStudio');
    expect(documentTitle({ kind: 'notFound' }, APPLETS)).toBe('Page not found · StepStudio');
  });
});

describe('sidebar preference', () => {
  function memory(): PreferenceStorage & { items: Map<string, string> } {
    const items = new Map<string, string>();
    return {
      items,
      getItem: (key) => items.get(key) ?? null,
      setItem: (key, value) => void items.set(key, value),
    };
  }

  it('starts collapsed, and remembers an expanded sidebar', () => {
    const storage = memory();
    expect(readSidebarOpen(storage)).toBe(false);
    writeSidebarOpen(storage, true);
    expect(readSidebarOpen(storage)).toBe(true);
    writeSidebarOpen(storage, false);
    expect(readSidebarOpen(storage)).toBe(false);
  });

  it('starts collapsed and keeps nothing where storage is blocked', () => {
    const blocked: PreferenceStorage = {
      getItem: () => {
        throw new DOMException('blocked', 'SecurityError');
      },
      setItem: () => {
        throw new DOMException('blocked', 'SecurityError');
      },
    };
    expect(readSidebarOpen(blocked)).toBe(false);
    expect(() => writeSidebarOpen(blocked, true)).not.toThrow();
    expect(readSidebarOpen(null)).toBe(false);
  });
});
