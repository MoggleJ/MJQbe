import type { Component } from 'svelte';

/** Mode d'affichage, comme `Mode` côté Rust (mjq-core/src/feature.rs). */
export type Mode = 'tv' | 'desktop';

/** Permission minimale, comme `Permission` côté Rust. */
export type Permission = 'everyone' | 'user' | 'admin';

/** Chargement paresseux d'un composant : rien n'est chargé tant que la page n'est pas ouverte. */
export type LazyComponent = () => Promise<{ default: Component }>;

/**
 * Déclaration d'une fonctionnalité côté interface.
 *
 * Le libellé du menu est la clé `features.<id>.title` de `locales/<langue>.json` du dossier.
 * Chaque dossier `ui/src/features/<id>/` exporte par défaut un `FeatureDef`
 * depuis son `index.ts`. Il est découvert automatiquement, sans toucher au cœur.
 */
export interface FeatureDef {
  /** Identique au `id` du manifeste Rust et au nom du dossier. */
  id: string;
  /** Tracé SVG 24×24 de l'icône du menu (attribut `d`). */
  icon: string;
  /** Position dans le menu (petit = haut). */
  order: number;
  modes: Mode[];
  permission: Permission;
  /** Page principale, chargée à l'ouverture. */
  page: LazyComponent;
  /** Section facultative dans Paramètres (issue #18). */
  settings?: LazyComponent;
}
