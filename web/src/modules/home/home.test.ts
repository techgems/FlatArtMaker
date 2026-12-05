import { describe, expect, it } from 'vitest';
import { createMemoryProjectStore, type ProjectSummary } from '../projects';
import { BENEFITS, HERO, PRIMARY_ACTION, PROOF, QUESTIONS, STEPS, TAGLINE } from './content';
import { RecentWork } from './recent-work.svelte';
import { latestProjects } from './utils/latest-projects';

const APPLETS = [
  { id: 'flat-art', name: 'Flat art' },
  { id: 'acrylic-flat-to-paint', name: 'Acrylic flat to paint' },
];

function summary(id: string, applet: string, updatedAt: number): ProjectSummary {
  return { id, applet, name: `${id}.svg`, createdAt: 0, updatedAt };
}

describe('latestProjects', () => {
  it("picks each applet's most recently changed project, in the applets' order", () => {
    const projects = [
      summary('old', 'flat-art', 10),
      summary('paint', 'acrylic-flat-to-paint', 5),
      summary('new', 'flat-art', 30),
    ];
    expect(latestProjects(projects, APPLETS)).toEqual([
      {
        appletId: 'flat-art',
        appletName: 'Flat art',
        projectId: 'new',
        projectName: 'new.svg',
        updatedAt: 30,
      },
      {
        appletId: 'acrylic-flat-to-paint',
        appletName: 'Acrylic flat to paint',
        projectId: 'paint',
        projectName: 'paint.svg',
        updatedAt: 5,
      },
    ]);
  });

  it('leaves out applets with no projects, and projects of unknown applets', () => {
    expect(latestProjects([summary('x', 'retired', 1)], APPLETS)).toEqual([]);
  });
});

describe('RecentWork', () => {
  it('starts loading, then lists the latest project per applet', async () => {
    const store = createMemoryProjectStore();
    const work = new RecentWork(store, APPLETS);
    expect(work.status).toBe('loading');
    await work.load();
    expect(work.status).toBe('ready');
    expect(work.items).toEqual([]);
  });
});

describe('content', () => {
  // Skill B1: no hyphens inside copy. Ranges and dashes are written out.
  const copy = [
    ...HERO.headline,
    HERO.subheadline,
    ...TAGLINE,
    ...BENEFITS.flatMap((b) => [b.title, b.text]),
    ...STEPS.flatMap((s) => [s.title, s.text]),
    ...QUESTIONS.flatMap((q) => [q.question, q.answer]),
    PRIMARY_ACTION.label,
    ...PRIMARY_ACTION.proof,
    PROOF.before,
    PROOF.after,
  ];

  it('has no hyphens or dashes', () => {
    for (const text of copy) expect(text, text).not.toMatch(/[-‐–—]/);
  });

  it('keeps the approved counts: five benefits, three steps, ten questions', () => {
    expect([BENEFITS.length, STEPS.length, QUESTIONS.length]).toEqual([5, 3, 10]);
  });

  it('states the tagline in at least two lines', () => {
    expect(TAGLINE.length).toBeGreaterThanOrEqual(2);
  });
});
