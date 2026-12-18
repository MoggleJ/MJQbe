/** Filtres purs du catalogue (recherche, catégorie, favoris), testés par Vitest. */
import type { Locale } from '../i18n/core';
import { localized, type CatalogApp } from './types';

/** Minuscules sans accents : « Météo » se trouve avec « meteo ». */
export function normalize(text: string): string {
  return text.normalize('NFD').replace(/\p{Diacritic}/gu, '').toLowerCase().trim();
}

/** Apps dont le nom (dans une des langues) ou un mot-clé contient la recherche. */
export function searchApps(apps: CatalogApp[], query: string): CatalogApp[] {
  const q = normalize(query);
  if (!q) return apps;
  return apps.filter((app) => {
    const names = typeof app.name === 'string' ? [app.name] : Object.values(app.name);
    return [...names, ...(app.keywords ?? [])].some((text) => text && normalize(text).includes(q));
  });
}

/** Filtre spécial « toutes les apps ». */
export const ALL = 'all';
/** Filtre spécial « favoris ». */
export const FAVORITES = 'favorites';

export function filterByCategory(apps: CatalogApp[], category: string, favorites: string[]): CatalogApp[] {
  if (category === ALL) return apps;
  if (category === FAVORITES) return favoriteApps(apps, favorites);
  return apps.filter((app) => app.category === category);
}

/** Favoris dans l'ordre où l'utilisateur les a ajoutés. */
export function favoriteApps(apps: CatalogApp[], favorites: string[]): CatalogApp[] {
  const byId = new Map(apps.map((app) => [app.id, app]));
  return favorites.map((id) => byId.get(id)).filter((app): app is CatalogApp => !!app);
}

/** Masque les apps du serveur maison quand il n'est pas configuré. */
export function availableApps(apps: CatalogApp[], serverConfigured: boolean): CatalogApp[] {
  return serverConfigured ? apps : apps.filter((app) => !app.requiresServer);
}

/** Ajoute ou retire un favori, sans muter la liste reçue. */
export function toggleFavorite(favorites: string[], id: string): string[] {
  return favorites.includes(id) ? favorites.filter((f) => f !== id) : [...favorites, id];
}

export function appName(app: CatalogApp, locale: Locale): string {
  return localized(app.name, locale);
}
