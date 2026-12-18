import { describe, expect, it } from 'vitest';
import { nextIndex } from './focus';

describe('nextIndex', () => {
  it('stops at the edges and handles empty lists', () => {
    expect(nextIndex(0, 3, -1)).toBe(0);
    expect(nextIndex(2, 3, 1)).toBe(2);
    expect(nextIndex(1, 3, 1)).toBe(2);
    expect(nextIndex(-1, 3, 1)).toBe(0);
    expect(nextIndex(-1, 3, -1)).toBe(2);
    expect(nextIndex(-1, 0, 1)).toBe(-1);
  });
});
