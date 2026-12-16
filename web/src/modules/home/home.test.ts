import { describe, expect, it } from 'vitest';
import { readyApplets } from '../applets';
import {
  BENEFITS,
  FINAL_CTA,
  FOOTER,
  HERO,
  MAKE,
  MAKE_CARDS,
  PRIMARY_ACTION,
  QUESTIONS,
  STEPS,
  TAGLINE,
} from './content';

describe('What can you make? cards', () => {
  const ready = readyApplets().map((applet) => applet.id);

  it('point only at ready applets', () => {
    for (const card of MAKE_CARDS) expect(ready, card.title).toContain(card.appletId);
  });

  it('give every ready applet at least one card', () => {
    const covered = new Set(MAKE_CARDS.map((card) => card.appletId));
    for (const id of ready) expect(covered.has(id), id).toBe(true);
  });

  it('give every picture alt text and a size', () => {
    for (const picture of MAKE_CARDS.flatMap((card) => [card.before, card.after])) {
      expect(picture.alt.length, picture.src).toBeGreaterThan(0);
      expect(picture.width * picture.height, picture.src).toBeGreaterThan(0);
    }
  });
});

describe('content', () => {
  // Skill B1: no hyphens inside copy. Ranges and dashes are written out.
  const copy = [
    ...HERO.headline,
    HERO.subheadline,
    PRIMARY_ACTION.label,
    ...PRIMARY_ACTION.proof,
    MAKE.heading,
    MAKE.sentence,
    MAKE.beforeLabel,
    MAKE.afterLabel,
    MAKE.action,
    ...MAKE_CARDS.flatMap((card) => [
      card.title,
      card.outputs,
      card.badge ?? '',
      card.description,
      ...card.chips,
      card.before.alt,
      card.after.alt,
    ]),
    ...TAGLINE,
    ...BENEFITS.flatMap((b) => [b.title, b.text]),
    ...STEPS.flatMap((s) => [s.title, s.text]),
    ...QUESTIONS.flatMap((q) => [q.question, q.answer]),
    FINAL_CTA.heading,
    FOOTER.summary,
    FOOTER.privacy,
    FOOTER.rights,
    FOOTER.status,
    FOOTER.makeHeading,
    FOOTER.supportHeading,
    FOOTER.supportNote,
  ];

  it('has no hyphens or dashes', () => {
    for (const text of copy) expect(text, text).not.toMatch(/[-‐–—]/);
  });

  it('keeps the approved counts: four benefits, three steps, eleven questions', () => {
    expect([BENEFITS.length, STEPS.length, QUESTIONS.length]).toEqual([4, 3, 11]);
  });

  it('states the tagline in at least two lines', () => {
    expect(TAGLINE.length).toBeGreaterThanOrEqual(2);
  });
});
