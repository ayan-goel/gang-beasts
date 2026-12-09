import { expect, it } from 'vitest';
import { AdaptiveQuality } from './AdaptiveQuality';

it('requires sustained load and longer recovery, and ignores suspended tabs', () => {
  const q = new AdaptiveQuality();
  const frames = (n: number, dt: number, visible = true) => {
    for (let i = 0; i < n; i++) q.observe(dt, visible);
  };
  frames(1, .75);
  frames(60, 1/60);
  expect(q.step).toBe(0);
  frames(50, .05);
  expect(q.step).toBe(2);
  frames(1000, 1/60, false);
  frames(400, 1/60);
  expect(q.step).toBe(2);
  frames(100, 1/60);
  expect(q.step).toBe(1);
  frames(500, 1/60);
  expect(q.step).toBe(0);
});
