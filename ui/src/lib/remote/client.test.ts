import { describe, expect, it } from 'vitest';
import { mockButtonFor } from './client';

describe('mockButtonFor', () => {
  it('maps the keyboard to remote buttons', () => {
    expect(mockButtonFor('ArrowUp')).toBe('up');
    expect(mockButtonFor('Enter')).toBe('ok');
    expect(mockButtonFor('Escape')).toBe('back');
    expect(mockButtonFor(' ')).toBe('other');
    expect(mockButtonFor('x')).toBeNull();
  });
});
