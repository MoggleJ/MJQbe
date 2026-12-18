/** Les 10 thèmes de couleur. Les variables elles-mêmes sont dans `themes.css`. */
export const THEMES = [
  'nuit',
  'ardoise',
  'ocean',
  'foret',
  'violet',
  'rubis',
  'ambre',
  'clair',
  'sable',
  'contraste',
] as const;
export type Theme = (typeof THEMES)[number];
export const DEFAULT_THEME: Theme = 'nuit';

export const TEXT_SIZES = ['s', 'm', 'l', 'xl'] as const;
export type TextSize = (typeof TEXT_SIZES)[number];
export const TEXT_SCALE: Record<TextSize, number> = { s: 0.9, m: 1, l: 1.2, xl: 1.4 };

/** Couleurs d'aperçu (fond, surface, accent) pour les pastilles du réglage. */
export const THEME_SWATCH: Record<Theme, [string, string, string]> = {
  nuit: ['#0f1220', '#181c2e', '#4f7cff'],
  ardoise: ['#16191d', '#21262c', '#7f9bb3'],
  ocean: ['#071a22', '#0e2a36', '#27c1d6'],
  foret: ['#0e1a12', '#17281c', '#4ccf7a'],
  violet: ['#170f26', '#231838', '#a77bff'],
  rubis: ['#1f0e14', '#301620', '#ff5a78'],
  ambre: ['#1d1507', '#2d2110', '#ffb020'],
  clair: ['#f4f6fb', '#ffffff', '#2f5fe0'],
  sable: ['#f6efe3', '#fffaf0', '#b5611c'],
  contraste: ['#000000', '#101010', '#ffe600'],
};

export function isTheme(v: unknown): v is Theme {
  return typeof v === 'string' && (THEMES as readonly string[]).includes(v);
}
export function isTextSize(v: unknown): v is TextSize {
  return typeof v === 'string' && (TEXT_SIZES as readonly string[]).includes(v);
}
