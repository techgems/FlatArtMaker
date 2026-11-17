import { describe, expect, it } from 'vitest';
import { ColourDraft } from './colour-draft.svelte';

describe('ColourDraft', () => {
  it('holds a colour only once the hex field has a whole one', () => {
    const draft = new ColourDraft({ r: 1, g: 2, b: 3 });
    expect(draft.text).toBe('#010203');
    draft.text = '#ff88';
    expect(draft.colour).toBeNull();
    // The swatch keeps a valid colour while the field is mid-edit.
    expect(draft.hex).toBe('#808080');
    draft.text = '#ff8800';
    expect(draft.colour).toEqual({ r: 255, g: 136, b: 0 });
    expect(draft.hex).toBe('#ff8800');
  });
});
