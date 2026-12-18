/**
 * État partagé du catalogue : apps, catégories et favoris de l'utilisateur.
 *
 * Toute fonctionnalité qui affiche des apps (accueil MJTV, MJDesktop,
 * Pour vous…) lit ce store plutôt que la source directement.
 */
import { readJson, writeJson } from '../storage/local';
import { availableApps, toggleFavorite } from './filter';
import { DEFAULT_FAVORITES, sampleSource } from './sample';
import type { Catalog, CatalogApp, CatalogSource } from './types';

const FAVORITES_KEY = 'favorites';
const isStringArray = (v: unknown): v is string[] => Array.isArray(v) && v.every((x) => typeof x === 'string');

const state = $state<{ catalog: Catalog; loaded: boolean; favorites: string[]; serverConfigured: boolean }>({
  catalog: { apps: [], categories: [] },
  loaded: false,
  favorites: readJson(FAVORITES_KEY, DEFAULT_FAVORITES, isStringArray),
  // Le serveur maison arrive en M5 (#26) : non configuré d'ici là.
  serverConfigured: false,
});

let source: CatalogSource = sampleSource;

/** Remplace la source (API locale quand #6/#14 seront prêts, ou tests). */
export function setCatalogSource(next: CatalogSource): void {
  source = next;
  state.loaded = false;
}

/** Charge le catalogue une fois (appel répété sans effet). */
export async function loadCatalog(): Promise<void> {
  if (state.loaded) return;
  state.catalog = await source.load();
  state.loaded = true;
}

/** Apps visibles sur ce hub (celles du serveur masquées s'il n'est pas configuré). */
export function apps(): CatalogApp[] {
  return availableApps(state.catalog.apps, state.serverConfigured);
}

export function categories() {
  return [...state.catalog.categories].sort((a, b) => a.order - b.order);
}

export function favorites(): string[] {
  return state.favorites;
}

export function isFavorite(id: string): boolean {
  return state.favorites.includes(id);
}

export function toggleFav(id: string): void {
  state.favorites = toggleFavorite(state.favorites, id);
  writeJson(FAVORITES_KEY, state.favorites);
}

export function isLoaded(): boolean {
  return state.loaded;
}
