import { describe, expect, it } from 'vitest';
import { buildCatalogs, flatten, interpolate, translate } from './core';

describe('i18n', () => {
  it('aplatit les dictionnaires', () => {
    expect(flatten({ a: { b: 'x', c: { d: 'y' } }, e: 'z' })).toEqual({ 'a.b': 'x', 'a.c.d': 'y', e: 'z' });
  });

  it('remplace les paramètres', () => {
    expect(interpolate('Version {version}', { version: '0.1.0' })).toBe('Version 0.1.0');
    expect(interpolate('Bonjour {nom}')).toBe('Bonjour {nom}');
  });

  it('range les fichiers des fonctionnalités sous features.<id>', () => {
    const catalogs = buildCatalogs(
      { fr: { a: 'un' }, en: { a: 'one' } },
      {
        '../../features/ma-conso/locales/fr.json': { title: 'Ma conso' },
        '../../features/ma-conso/locales/en.json': { title: 'My usage' },
      },
    );
    expect(catalogs.fr['features.ma-conso.title']).toBe('Ma conso');
    expect(catalogs.en['features.ma-conso.title']).toBe('My usage');
  });

  it('se replie sur le français puis sur la clé', () => {
    const catalogs = { fr: { a: 'un', b: 'deux' }, en: { a: 'one' } };
    expect(translate(catalogs, 'en', 'a')).toBe('one');
    expect(translate(catalogs, 'en', 'b')).toBe('deux');
    expect(translate(catalogs, 'en', 'inconnue')).toBe('inconnue');
  });
});
