/**
 * i18n maison, sans dépendance : français par défaut, anglais ensuite.
 * Les textes sont embarqués dans le build (hors ligne).
 *
 * Usage : `import { t } from '$lib/i18n'` puis `{t('app.tagline')}`.
 * Clés d'une fonctionnalité : `features.<id>.<clé>` (fichiers
 * `ui/src/features/<id>/locales/<lang>.json`).
 */
import { DEFAULT_LOCALE, type Locale, type Tree, buildCatalogs, isLocale, translate } from './core';
import fr from '../../../locales/fr.json';
import en from '../../../locales/en.json';

export { LOCALES, type Locale } from './core';

const STORAGE_KEY = 'mjqbe.locale';

const catalogs = buildCatalogs(
  { fr, en },
  import.meta.glob<Tree>('../../features/*/locales/*.json', { eager: true, import: 'default' }),
);

function storedLocale(): Locale {
  try {
    const value = globalThis.localStorage?.getItem(STORAGE_KEY);
    return isLocale(value) ? value : DEFAULT_LOCALE;
  } catch {
    return DEFAULT_LOCALE;
  }
}

const state = $state<{ locale: Locale }>({ locale: storedLocale() });

/** Langue courante (réactive). */
export function locale(): Locale {
  return state.locale;
}

/**
 * Change de langue et la mémorise. Jalon M0 : stockage local du navigateur ;
 * passera dans les réglages de l'utilisateur avec la base (#6, #12).
 */
export function setLocale(next: Locale): void {
  state.locale = next;
  try {
    globalThis.localStorage?.setItem(STORAGE_KEY, next);
  } catch {
    // Stockage indisponible : la langue reste valable pour la session.
  }
  if (typeof document !== 'undefined') document.documentElement.lang = next;
}

/** Traduit une clé dans la langue courante (réactif dans les composants). */
export function t(key: string, params?: Record<string, string | number>): string {
  return translate(catalogs, state.locale, key, params);
}

if (typeof document !== 'undefined') document.documentElement.lang = state.locale;
