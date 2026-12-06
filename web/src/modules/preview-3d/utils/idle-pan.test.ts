import { describe, expect, it } from 'vitest';
import { createIdlePan } from './idle-pan';

const MINUTE = { enabled: true, turnSeconds: 60 };

describe('createIdlePan', () => {
  it('turns by nothing on the first frame, then by the elapsed share of a turn', () => {
    const pan = createIdlePan(MINUTE);
    expect(pan.step(1000)).toBe(0);
    // 100 ms of a 60 s turn.
    expect(pan.step(1100)).toBeCloseTo((2 * Math.PI * 100) / 60_000);
  });

  it('completes one turn in `turnSeconds` of frames', () => {
    const pan = createIdlePan({ enabled: true, turnSeconds: 10 });
    let total = pan.step(0);
    for (let now = 16; now <= 10_000; now += 16) total += pan.step(now);
    // The last full frame ends a few ms short of 10 s.
    expect(total).toBeCloseTo(2 * Math.PI, 1);
  });

  it('caps a long gap, so a hidden view does not jump on return', () => {
    const pan = createIdlePan(MINUTE);
    pan.step(0);
    expect(pan.step(60_000)).toBeCloseTo((2 * Math.PI * 100) / 60_000);
  });

  it('starts again from nothing after a pause', () => {
    const pan = createIdlePan(MINUTE);
    pan.step(0);
    pan.step(16);
    pan.pause();
    expect(pan.step(5000)).toBe(0);
    expect(pan.active).toBe(true);
  });

  it('ignores a clock that goes backwards', () => {
    const pan = createIdlePan(MINUTE);
    pan.step(500);
    expect(pan.step(400)).toBe(0);
  });

  it('stays stopped once stopped, and never resumes', () => {
    const pan = createIdlePan(MINUTE);
    pan.step(0);
    pan.stop();
    expect(pan.active).toBe(false);
    expect(pan.step(16)).toBe(0);
    expect(pan.step(32)).toBe(0);
    pan.pause();
    expect(pan.active).toBe(false);
  });

  it('never starts when disabled (reduced motion)', () => {
    const pan = createIdlePan({ enabled: false, turnSeconds: 60 });
    expect(pan.active).toBe(false);
    expect(pan.step(0)).toBe(0);
    expect(pan.step(16)).toBe(0);
  });
});
