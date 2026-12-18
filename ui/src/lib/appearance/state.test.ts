import { describe, expect, it } from 'vitest';
import { sanitize } from './state.svelte';

describe('sanitize', () => {
  it('donne les défauts pour une valeur vide ou invalide', () => {
    expect(sanitize({})).toEqual({ layout: 'grid', iconSize: 'm', theme: 'nuit', textSize: 'm' });
    expect(sanitize({ theme: 'x', textSize: 3, iconSize: 'xl', layout: 'carte' })).toEqual(
      sanitize({}),
    );
  });
  it('garde les valeurs valides', () => {
    expect(sanitize({ theme: 'clair', textSize: 'xl', iconSize: 'l', layout: 'list' })).toEqual({
      layout: 'list',
      iconSize: 'l',
      theme: 'clair',
      textSize: 'xl',
    });
  });
});
