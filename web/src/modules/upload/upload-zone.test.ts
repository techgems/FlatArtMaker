import { describe, expect, it, vi } from 'vitest';
import { UploadZone } from './upload-zone.svelte';

const svg = new File(['<svg/>'], 'art.svg', { type: 'image/svg+xml' });
const pdf = new File([new Uint8Array([1])], 'art.pdf', { type: 'application/pdf' });

describe('UploadZone', () => {
  it('passes on the first file when it is an SVG', () => {
    const onfile = vi.fn();
    new UploadZone(onfile).take([svg, pdf]);
    expect(onfile).toHaveBeenCalledWith(svg);
  });

  it('takes an SVG the system gave no type, and types it', () => {
    const onfile = vi.fn<(file: File) => void>();
    const untyped = new File(['<svg/>'], 'art.SVG', { type: '' });
    new UploadZone(onfile).take([untyped]);
    const taken = onfile.mock.lastCall?.[0];
    expect(taken?.name).toBe('art.SVG');
    expect(taken?.type).toBe('image/svg+xml');
  });

  it.each([
    ['art.png', 'image/png'],
    ['art.jpg', 'image/jpeg'],
    ['art.webp', 'image/webp'],
    ['art.pdf', 'application/pdf'],
  ])('refuses %s, saying only SVGs are accepted and how to vectorise', (name, type) => {
    const onfile = vi.fn();
    const zone = new UploadZone(onfile);
    zone.take([new File([new Uint8Array([1])], name, { type })]);
    expect(onfile).not.toHaveBeenCalled();
    expect(zone.rejected).toContain(name);
    expect(zone.rejected).toMatch(/Only SVG files are accepted/);
    expect(zone.rejected).toMatch(/Affinity \(Vector → Image Trace\)/);
    expect(zone.rejected).toMatch(/Inkscape \(Path → Trace Bitmap\)/);
  });

  it('clears the refusal once an SVG is taken', () => {
    const zone = new UploadZone(vi.fn());
    zone.take([pdf]);
    zone.take([svg]);
    expect(zone.rejected).toBeNull();
  });
});
