import { describe, expect, it } from 'vitest';
import { STEPS, nextStep, prevStep } from './steps';

describe('wizard steps', () => {
  it('has the 8 steps of the spec, without any TV/PS4 power step', () => {
    expect(STEPS).toEqual(['language', 'network', 'remote', 'server', 'majordome', 'admin', 'theme', 'done']);
    expect(STEPS.some((s) => /tv|ps4|power/.test(s))).toBe(false);
  });
  it('stops at both ends', () => {
    expect(prevStep('language')).toBe('language');
    expect(nextStep('done')).toBe('done');
    expect(nextStep('language')).toBe('network');
    expect(prevStep('theme')).toBe('admin');
  });
});
