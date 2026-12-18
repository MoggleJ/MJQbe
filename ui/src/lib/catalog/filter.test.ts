import { describe, expect, it } from 'vitest';
import {
  ALL,
  FAVORITES,
  availableApps,
  favoriteApps,
  filterByCategory,
  normalize,
  searchApps,
  toggleFavorite,
} from './filter';
import { SAMPLE_CATALOG } from './sample';
import { localized } from './types';

const apps = SAMPLE_CATALOG.apps;
const ids = (list: { id: string }[]) => list.map((a) => a.id);

describe('recherche', () => {
  it('ignore la casse et les accents', () => {
    expect(normalize('  Météo ')).toBe('meteo');
    expect(ids(searchApps(apps, 'METEO'))).toEqual(['weather']);
  });

  it('cherche dans les deux langues et les mots-clés', () => {
    expect(ids(searchApps(apps, 'weather'))).toEqual(['weather']);
    expect(ids(searchApps(apps, 'disney'))).toEqual(['disney-plus']);
    expect(ids(searchApps(apps, 'internet'))).toEqual(['browser']);
  });

  it('renvoie tout pour une recherche vide et rien pour une absente', () => {
    expect(searchApps(apps, '  ')).toHaveLength(apps.length);
    expect(searchApps(apps, 'zzz')).toEqual([]);
  });
});

describe('catégories et favoris', () => {
  const favs = ['twitch', 'netflix', 'inconnue'];

  it('filtre par catégorie, toutes ou favoris', () => {
    expect(filterByCategory(apps, ALL, favs)).toHaveLength(apps.length);
    expect(ids(filterByCategory(apps, 'music', favs))).toEqual(['spotify']);
    expect(ids(filterByCategory(apps, FAVORITES, favs))).toEqual(['twitch', 'netflix']);
  });

  it("garde l'ordre d'ajout des favoris et ignore les apps disparues", () => {
    expect(ids(favoriteApps(apps, favs))).toEqual(['twitch', 'netflix']);
  });

  it('ajoute et retire un favori sans muter', () => {
    const before = ['netflix'];
    expect(toggleFavorite(before, 'youtube')).toEqual(['netflix', 'youtube']);
    expect(toggleFavorite(before, 'netflix')).toEqual([]);
    expect(before).toEqual(['netflix']);
  });

  it('masque Jellyfin sans serveur maison', () => {
    expect(ids(availableApps(apps, false))).not.toContain('jellyfin');
    expect(ids(availableApps(apps, true))).toContain('jellyfin');
  });
});

describe('localized', () => {
  it('choisit la langue, sinon se replie', () => {
    expect(localized({ fr: 'Météo', en: 'Weather' }, 'en')).toBe('Weather');
    expect(localized({ fr: 'Seulement FR' }, 'en')).toBe('Seulement FR');
    expect(localized('Netflix', 'fr')).toBe('Netflix');
  });
});

describe('catalogue d’exemple', () => {
  it('a des identifiants uniques en kebab-case et des catégories connues', () => {
    const catIds = new Set(SAMPLE_CATALOG.categories.map((c) => c.id));
    const seen = new Set<string>();
    for (const app of apps) {
      expect(app.id).toMatch(/^[a-z0-9]+(-[a-z0-9]+)*$/);
      expect(seen.has(app.id)).toBe(false);
      seen.add(app.id);
      if (app.category) expect(catIds.has(app.category)).toBe(true);
    }
  });

  it("n'utilise aucun logo distant (hors ligne)", () => {
    for (const app of apps) expect(JSON.stringify(app.logo)).not.toMatch(/https?:/);
  });
});
