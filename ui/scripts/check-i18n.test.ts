import { mkdtempSync, mkdirSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';
// @ts-expect-error script Node en JavaScript, sans déclaration de types
import { checkI18n, findHardcodedText } from './check-i18n.mjs';

function fixture(files: Record<string, string>): string {
  const dir = mkdtempSync(join(tmpdir(), 'mjq-i18n-'));
  for (const [path, content] of Object.entries(files)) {
    mkdirSync(join(dir, path, '..'), { recursive: true });
    writeFileSync(join(dir, path), content);
  }
  return dir;
}

const ok = {
  'locales/fr.json': '{"a":{"b":"Bonjour"}}',
  'locales/en.json': '{"a":{"b":"Hello"}}',
  'src/features/demo/locales/fr.json': '{"title":"Démo"}',
  'src/features/demo/locales/en.json': '{"title":"Demo"}',
  'src/App.svelte': "<script>import { t } from 'x';</script>\n<h1>MJQbe</h1><p>{t('a.b')}</p>",
};

describe('contrôle i18n', () => {
  it("passe sur l'interface réelle", () => {
    expect(checkI18n(join(__dirname, '..'))).toEqual([]);
  });

  it('passe sur un projet correct', () => {
    expect(checkI18n(fixture(ok))).toEqual([]);
  });

  it('échoue si une clé manque dans une langue', () => {
    const errors = checkI18n(fixture({ ...ok, 'locales/en.json': '{"a":{}}' }));
    expect(errors.join('\n')).toContain('« a.b » absente en en');
  });

  it("échoue si une fonctionnalité n'a pas de titre", () => {
    const errors = checkI18n(
      fixture({ ...ok, 'src/features/demo/locales/en.json': '{}', 'src/features/demo/locales/fr.json': '{}' }),
    );
    expect(errors.join('\n')).toContain('title');
  });

  it('échoue sur une clé inconnue', () => {
    const errors = checkI18n(fixture({ ...ok, 'src/App.svelte': "<p>{t('a.zz')}</p>" }));
    expect(errors.join('\n')).toContain('« a.zz » inconnue');
  });

  it('repère le texte en dur', () => {
    expect(findHardcodedText('<p>Bonjour</p>')).toEqual(['Bonjour']);
    expect(findHardcodedText('<img alt="Logo" />')).toEqual(['alt="Logo"']);
    expect(findHardcodedText("<p>{t('a')}</p><img alt=\"\" /><b>MJQbe</b>")).toEqual([]);
    expect(findHardcodedText('<button onclick={() => go({ a: 1 })}>{label}</button>')).toEqual([]);
  });
});
