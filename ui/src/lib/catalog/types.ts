/**
 * Contrat du catalogue d'applications côté interface.
 *
 * Les données viendront de la base SQLite (#6) via l'API locale (#14). D'ici
 * là, `sample.ts` fournit un catalogue d'exemple embarqué. Toute source
 * implémente `CatalogSource` : l'accueil ne dépend que de ce contrat.
 */
import type { Locale } from '../i18n/core';

/** Texte traduit (nom d'app ou de catégorie saisi par l'admin dans une langue ou dans les deux). */
export type LocalizedText = string | Partial<Record<Locale, string>>;

/**
 * Types d'app (alignés sur #6) : site web, site avec DRM (Chromium), app
 * native installée, service du serveur maison, écran interne de MJQbe.
 */
export type AppKind = 'web' | 'web-drm' | 'native' | 'server' | 'system';

/**
 * Logo embarqué (hors ligne) :
 * - `brand` : tracé Simple Icons (CC0) rempli, sur fond de couleur de marque ;
 * - `glyph` : pictogramme au trait (apps génériques : Navigateur, Météo…) ;
 * - `text` : repli en lettres (ex. « D+ ») quand aucun logo libre n'existe.
 */
export type AppLogo =
  | { kind: 'brand'; path: string; bg: string; fg: string }
  | { kind: 'glyph'; path: string; bg: string; fg: string }
  | { kind: 'text'; text: string; bg: string; fg: string };

export interface CatalogApp {
  /** Identifiant stable en kebab-case. */
  id: string;
  name: LocalizedText;
  kind: AppKind;
  /** Adresse ouverte au lancement (#9). */
  url: string;
  /** Catégorie par défaut (globale, gérée par l'admin). `null` = sans catégorie. */
  category: string | null;
  logo: AppLogo;
  /** Mots-clés de recherche en plus du nom (facultatif). */
  keywords?: string[];
  /** Masquée si le serveur maison n'est pas configuré (type `server`). */
  requiresServer?: boolean;
}

export interface CatalogCategory {
  id: string;
  name: LocalizedText;
  /** Position (petit = premier). */
  order: number;
}

export interface Catalog {
  apps: CatalogApp[];
  categories: CatalogCategory[];
}

/** Source du catalogue : exemple embarqué aujourd'hui, API locale demain. */
export interface CatalogSource {
  load(): Promise<Catalog>;
}

/** Carte « Pour vous » (données factices en M1, vraie source en M6 #28). */
export interface ForYouItem {
  id: string;
  appId: string;
  title: LocalizedText;
  /** Nouveauté, direct ou titre plus ancien à redécouvrir. */
  tag: 'new' | 'live' | 'old';
  /** Illustration embarquée : dégradé CSS + tracé SVG 160×90. */
  art: { background: string; path: string; fill: string };
}

/** Texte dans la langue voulue, sinon dans l'autre, sinon chaîne vide. */
export function localized(text: LocalizedText, locale: Locale): string {
  if (typeof text === 'string') return text;
  return text[locale] ?? Object.values(text).find(Boolean) ?? '';
}
