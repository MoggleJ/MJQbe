/**
 * Réglages d'apparence lus par l'accueil et les autres écrans.
 *
 * Socle minimal posé par #7 (disposition et taille des icônes) ; #10 le
 * complète (10 thèmes, taille du texte S/M/L/XL, écran de réglage). Les
 * écrans lisent ces valeurs ou les variables CSS `--icon-size` et
 * `--text-scale` posées sur `<html>`, jamais de tailles en dur.
 */
import { readJson, writeJson } from '../storage/local';

export type Layout = 'grid' | 'list';
export type IconSize = 's' | 'm' | 'l';

export const ICON_PX: Record<IconSize, number> = { s: 36, m: 48, l: 64 };

export interface Appearance {
  layout: Layout;
  iconSize: IconSize;
}

const DEFAULTS: Appearance = { layout: 'grid', iconSize: 'm' };
const KEY = 'appearance';

function isObject(v: unknown): v is Partial<Appearance> {
  return typeof v === 'object' && v !== null;
}

const stored = readJson<Partial<Appearance>>(KEY, {}, isObject);
const state = $state<Appearance>({
  layout: stored.layout === 'list' ? 'list' : DEFAULTS.layout,
  iconSize: stored.iconSize && stored.iconSize in ICON_PX ? stored.iconSize : DEFAULTS.iconSize,
});

export function appearance(): Readonly<Appearance> {
  return state;
}

function apply(): void {
  if (typeof document === 'undefined') return;
  document.documentElement.style.setProperty('--icon-size', `${ICON_PX[state.iconSize]}px`);
}

/** Change un réglage, l'applique à chaud et le mémorise. */
export function setAppearance(patch: Partial<Appearance>): void {
  Object.assign(state, patch);
  writeJson(KEY, { ...state });
  apply();
}

apply();
