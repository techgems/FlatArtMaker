import { describe, expect, it } from 'vitest';
import { APPLETS, findApplet, readyApplets } from './registry';

describe('applet registry', () => {
  it('gives every applet its own id and path', () => {
    const ids = APPLETS.map((applet) => applet.id);
    const paths = APPLETS.map((applet) => applet.path);
    expect(new Set(ids).size).toBe(ids.length);
    expect(new Set(paths).size).toBe(paths.length);
  });

  it('uses one lowercase path segment per applet, never the home path', () => {
    for (const applet of APPLETS) expect(applet.path).toMatch(/^\/[a-z0-9]+(-[a-z0-9]+)*$/);
  });

  it('names and describes every applet', () => {
    for (const applet of APPLETS) {
      expect(applet.name.trim()).not.toBe('');
      expect(applet.description.trim()).not.toBe('');
    }
  });

  it('lists flat art and acrylic flat to paint as ready', () => {
    expect(readyApplets().map((applet) => applet.id)).toEqual([
      'flat-art',
      'acrylic-flat-to-paint',
    ]);
    expect(findApplet('acrylic-flat-to-paint')?.status).toBe('ready');
  });

  it('finds nothing for an unknown id', () => {
    expect(findApplet('nope')).toBeUndefined();
  });

  it('keeps only ready applets, each with a page', () => {
    for (const applet of readyApplets()) expect(typeof applet.page).toBe('function');
  });
});
