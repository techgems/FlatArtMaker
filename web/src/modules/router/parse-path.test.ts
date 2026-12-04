import { describe, expect, it } from 'vitest';
import { appletUrl, parsePath, type RoutedApplet } from './parse-path';

const flatArt: RoutedApplet = { id: 'flat-art', path: '/flat-art' };
const applets: readonly RoutedApplet[] = [flatArt, { id: 'other', path: '/other' }];

describe('parsePath', () => {
  it('maps / to home', () => {
    expect(parsePath('/', applets)).toEqual({ kind: 'home' });
    expect(parsePath('', applets)).toEqual({ kind: 'home' });
  });

  it('maps an applet path to its project list', () => {
    expect(parsePath('/flat-art', applets)).toEqual({
      kind: 'applet',
      appletId: 'flat-art',
      projectId: null,
    });
    expect(parsePath('/other', applets)).toEqual({
      kind: 'applet',
      appletId: 'other',
      projectId: null,
    });
  });

  it('maps an applet path and an id to that project', () => {
    expect(parsePath('/flat-art/0b6f-12', applets)).toEqual({
      kind: 'applet',
      appletId: 'flat-art',
      projectId: '0b6f-12',
    });
  });

  it('ignores a trailing slash and the case of the applet path', () => {
    expect(parsePath('/flat-art/', applets)).toEqual(parsePath('/flat-art', applets));
    expect(parsePath('/Flat-Art/abc', applets)).toEqual(parsePath('/flat-art/abc', applets));
  });

  it('decodes the project id', () => {
    expect(parsePath('/flat-art/a%20b', applets)).toMatchObject({ projectId: 'a b' });
  });

  it('treats anything else as not found', () => {
    for (const path of [
      '/nope',
      '/flat-art/a/b',
      '/flat-artx',
      '/flat-art/%E0%A4%A',
      '/index.html',
    ]) {
      expect(parsePath(path, applets)).toEqual({ kind: 'notFound' });
    }
  });

  it('knows only the applets it is given', () => {
    expect(parsePath('/flat-art', [])).toEqual({ kind: 'notFound' });
  });
});

describe('appletUrl', () => {
  it('builds the list and project URLs that parsePath reads back', () => {
    expect(appletUrl(flatArt)).toBe('/flat-art');
    expect(appletUrl(flatArt, 'a b/c')).toBe('/flat-art/a%20b%2Fc');
    expect(parsePath(appletUrl(flatArt, 'a b/c'), applets)).toMatchObject({ projectId: 'a b/c' });
  });
});
