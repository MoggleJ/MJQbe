import { describe, expect, it } from 'vitest';
import { THEMES, THEME_SWATCH, isTextSize, isTheme } from './themes';
import css from './themes.css?inline';

describe('thèmes', () => {
  it('en propose exactement 10, tous avec un aperçu', () => {
    expect(THEMES).toHaveLength(10);
    for (const t of THEMES) expect(THEME_SWATCH[t]).toHaveLength(3);
  });
  it('valide les identifiants', () => {
    expect(isTheme('ocean')).toBe(true);
    expect(isTheme('rose')).toBe(false);
    expect(isTextSize('xl')).toBe(true);
    expect(isTextSize('xxl')).toBe(false);
  });
  it('définit chaque thème dans themes.css (sauf le thème par défaut, dans app.css)', () => {
    for (const t of THEMES.filter((x) => x !== 'nuit')) {
      expect(css).toContain(`[data-theme="${t}"]`);
    }
  });
});
