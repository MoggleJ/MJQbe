import { describe, expect, it } from 'vitest';
import { buildRegistry, features, visibleFeatures } from './registry';
import type { FeatureDef } from './types';

const page = async () => ({ default: (() => {}) as never });
const def = (id: string, extra: Partial<FeatureDef> = {}): FeatureDef => ({
  id,
  label: id,
  icon: '',
  order: 10,
  modes: ['tv', 'desktop'],
  permission: 'everyone',
  page,
  ...extra,
});

describe('registre des fonctionnalités', () => {
  it('trie par ordre puis par id', () => {
    const list = buildRegistry({
      '../../features/b/index.ts': { default: def('b', { order: 2 }) },
      '../../features/a/index.ts': { default: def('a', { order: 2 }) },
      '../../features/z/index.ts': { default: def('z', { order: 1 }) },
    });
    expect(list.map((f) => f.id)).toEqual(['z', 'a', 'b']);
  });

  it('refuse un id invalide ou un dossier mal nommé', () => {
    expect(() => buildRegistry({ '../../features/Ma Conso/index.ts': { default: def('Ma Conso') } })).toThrow();
    expect(() => buildRegistry({ '../../features/autre/index.ts': { default: def('about') } })).toThrow();
  });

  it('filtre par mode et permission', () => {
    const list = [def('tous'), def('admin', { permission: 'admin' }), def('tv', { modes: ['tv'] })];
    expect(visibleFeatures(list, 'desktop', 'user').map((f) => f.id)).toEqual(['tous']);
    expect(visibleFeatures(list, 'tv', 'admin').map((f) => f.id)).toEqual(['tous', 'admin', 'tv']);
  });

  it('découvre la fonctionnalité « about »', () => {
    expect(features.some((f) => f.id === 'about')).toBe(true);
  });
});
