/**
 * Réglages d'apparence lus par l'accueil et les autres écrans.
 *
 * Étend le socle posé par #7 (disposition, taille des icônes) avec les 10
 * thèmes et la taille du texte (#10). Les écrans lisent ces valeurs ou les
 * variables CSS (`--icon-size`, `--text-scale`, `--bg`…) posées sur `<html>`,
 * jamais de tailles ni de couleurs en dur.
 */
import { readJson, writeJson } from '../storage/local';
import {
  DEFAULT_THEME,
  TEXT_SCALE,
  isTextSize,
  isTheme,
  type TextSize,
  type Theme,
} from './themes';

export type Layout = 'grid' | 'list';
export type IconSize = 's' | 'm' | 'l';

export const ICON_PX: Record<IconSize, number> = { s: 36, m: 48, l: 64 };

export interface Appearance {
  layout: Layout;
  iconSize: IconSize;
  theme: Theme;
  textSize: TextSize;
}

const DEFAULTS: Appearance = { layout: 'grid', iconSize: 'm', theme: DEFAULT_THEME, textSize: 'm' };
const KEY = 'appearance';

function isObject(v: unknown): v is Partial<Record<keyof Appearance, unknown>> {
  return typeof v === 'object' && v !== null;
}

/** Réglages valides extraits d'une valeur lue du stockage ; le reste retombe sur les défauts. */
export function sanitize(raw: Partial<Record<keyof Appearance, unknown>>): Appearance {
  return {
    layout: raw.layout === 'list' ? 'list' : DEFAULTS.layout,
    iconSize:
      typeof raw.iconSize === 'string' && raw.iconSize in ICON_PX
        ? (raw.iconSize as IconSize)
        : DEFAULTS.iconSize,
    theme: isTheme(raw.theme) ? raw.theme : DEFAULTS.theme,
    textSize: isTextSize(raw.textSize) ? raw.textSize : DEFAULTS.textSize,
  };
}

const state = $state<Appearance>(sanitize(readJson(KEY, {}, isObject)));

export function appearance(): Readonly<Appearance> {
  return state;
}

function apply(): void {
  if (typeof document === 'undefined') return;
  const root = document.documentElement;
  root.dataset.theme = state.theme;
  root.style.setProperty('--icon-size', `${ICON_PX[state.iconSize]}px`);
  root.style.setProperty('--text-scale', String(TEXT_SCALE[state.textSize]));
}

/** Change un réglage, l'applique à chaud et le mémorise. */
export function setAppearance(patch: Partial<Appearance>): void {
  Object.assign(state, sanitize({ ...state, ...patch }));
  writeJson(KEY, { ...state });
  apply();
}

/** Remet tous les réglages d'apparence par défaut. */
export function resetAppearance(): void {
  setAppearance({ ...DEFAULTS });
}

apply();
