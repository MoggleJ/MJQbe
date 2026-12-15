/** Fonctions pures de traduction, sans état (testées par Vitest). */

export const LOCALES = ['fr', 'en'] as const;
export type Locale = (typeof LOCALES)[number];
export const DEFAULT_LOCALE: Locale = 'fr';

/** Dictionnaire JSON imbriqué. */
export interface Tree {
  [key: string]: string | Tree;
}

export type Messages = Record<string, string>;

export function isLocale(value: unknown): value is Locale {
  return typeof value === 'string' && (LOCALES as readonly string[]).includes(value);
}

/** Aplatit `{ a: { b: "x" } }` en `{ "a.b": "x" }`. */
export function flatten(tree: Tree, prefix = ''): Messages {
  const out: Messages = {};
  for (const [key, value] of Object.entries(tree)) {
    const path = prefix ? `${prefix}.${key}` : key;
    if (typeof value === 'string') out[path] = value;
    else Object.assign(out, flatten(value, path));
  }
  return out;
}

/** Remplace `{nom}` par les paramètres. Un paramètre absent reste visible tel quel. */
export function interpolate(text: string, params: Record<string, string | number> = {}): string {
  return text.replace(/\{(\w+)\}/g, (match, name: string) =>
    name in params ? String(params[name]) : match,
  );
}

/**
 * Traduit une clé. Repli : langue par défaut, puis la clé elle-même
 * (visible à l'écran, jamais d'exception).
 */
export function translate(
  catalogs: Record<Locale, Messages>,
  locale: Locale,
  key: string,
  params?: Record<string, string | number>,
): string {
  const text = catalogs[locale][key] ?? catalogs[DEFAULT_LOCALE][key] ?? key;
  return interpolate(text, params);
}

/**
 * Construit les catalogues : fichiers communs `ui/locales/<lang>.json`
 * + fichiers de chaque fonctionnalité, rangés sous `features.<id>.`.
 */
export function buildCatalogs(
  common: Record<string, Tree>,
  features: Record<string, Tree>,
): Record<Locale, Messages> {
  const catalogs = {} as Record<Locale, Messages>;
  for (const locale of LOCALES) catalogs[locale] = flatten(common[locale] ?? {});
  for (const [path, tree] of Object.entries(features)) {
    const match = path.match(/features\/([^/]+)\/locales\/(\w+)\.json$/);
    if (!match) continue;
    const [, id, locale] = match;
    if (!isLocale(locale)) continue;
    Object.assign(catalogs[locale], flatten(tree, `features.${id}`));
  }
  return catalogs;
}
