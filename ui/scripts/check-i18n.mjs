#!/usr/bin/env node
// Contrôle des traductions de MJQbe.
//
// 1. Mêmes clés en français et en anglais (fichiers communs et fichiers de
//    chaque fonctionnalité), aucune valeur vide.
// 2. Chaque fonctionnalité a un titre (`features.<id>.title`, utilisé par le menu).
// 3. Chaque clé utilisée via t('…') existe.
// 4. Aucun texte en dur dans le balisage Svelte (texte visible et attributs
//    aria-label, title, placeholder, alt, label).
//
// Usage : node scripts/check-i18n.mjs [dossier-ui]. Code de sortie 1 en cas d'erreur.

import { readFileSync, readdirSync, existsSync, statSync } from 'node:fs';
import { join, relative, resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

export const LOCALES = ['fr', 'en'];
/** Textes autorisés en dur : noms propres, identiques dans toutes les langues. */
export const ALLOWED_TEXT = new Set(['MJQbe', 'MJTV', 'MJDesktop']);
const TEXT_ATTRIBUTES = ['aria-label', 'title', 'placeholder', 'alt', 'label'];

function flatten(tree, prefix = '') {
  const out = {};
  for (const [key, value] of Object.entries(tree)) {
    const path = prefix ? `${prefix}.${key}` : key;
    if (typeof value === 'string') out[path] = value;
    else if (value && typeof value === 'object') Object.assign(out, flatten(value, path));
    else out[path] = '';
  }
  return out;
}

function readJson(file, errors, root) {
  try {
    return JSON.parse(readFileSync(file, 'utf8'));
  } catch (err) {
    errors.push(`${relative(root, file)} : JSON invalide (${err.message})`);
    return {};
  }
}

function walk(dir, exts, out = []) {
  if (!existsSync(dir)) return out;
  for (const name of readdirSync(dir)) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) walk(path, exts, out);
    else if (exts.some((ext) => name.endsWith(ext))) out.push(path);
  }
  return out;
}

/** Compare un jeu de fichiers {fr, en} et renvoie le catalogue français aplati. */
function checkSet(label, files, prefix, errors, root) {
  const flat = {};
  for (const locale of LOCALES) {
    if (!existsSync(files[locale])) {
      errors.push(`${label} : fichier manquant ${relative(root, files[locale])}`);
      flat[locale] = {};
    } else {
      flat[locale] = flatten(readJson(files[locale], errors, root), prefix);
    }
  }
  const [ref, ...others] = LOCALES;
  for (const other of others) {
    for (const key of Object.keys(flat[ref]))
      if (!(key in flat[other])) errors.push(`${label} : clé « ${key} » absente en ${other}`);
    for (const key of Object.keys(flat[other]))
      if (!(key in flat[ref])) errors.push(`${label} : clé « ${key} » absente en ${ref}`);
  }
  for (const locale of LOCALES)
    for (const [key, value] of Object.entries(flat[locale]))
      if (!value.trim()) errors.push(`${label} : clé « ${key} » vide en ${locale}`);
  return flat[ref];
}

/** Retire les expressions `{…}` (imbriquées comprises). */
function stripExpressions(text) {
  let previous;
  do {
    previous = text;
    text = text.replace(/\{[^{}]*\}/g, ' ');
  } while (text !== previous);
  return text;
}

/** Textes en dur dans un composant Svelte. */
export function findHardcodedText(source) {
  let markup = source
    .replace(/<script[\s\S]*?<\/script>/g, '')
    .replace(/<style[\s\S]*?<\/style>/g, '')
    .replace(/<!--[\s\S]*?-->/g, '');
  markup = stripExpressions(markup);
  const found = [];
  const attr = new RegExp(`\\s(${TEXT_ATTRIBUTES.join('|')})="([^"]*)"`, 'g');
  for (const [, name, value] of markup.matchAll(attr))
    if (/\p{L}/u.test(value) && !ALLOWED_TEXT.has(value.trim())) found.push(`${name}="${value}"`);
  for (const chunk of markup.replace(/<[^>]*>/g, '\n').split('\n')) {
    const text = chunk.trim();
    if (text && /\p{L}/u.test(text) && !ALLOWED_TEXT.has(text)) found.push(text);
  }
  return found;
}

export function checkI18n(uiDir) {
  const root = resolve(uiDir);
  const errors = [];
  const known = {
    ...checkSet(
      'ui/locales',
      Object.fromEntries(LOCALES.map((l) => [l, join(root, 'locales', `${l}.json`)])),
      '',
      errors,
      root,
    ),
  };

  const featuresDir = join(root, 'src', 'features');
  if (existsSync(featuresDir)) {
    for (const id of readdirSync(featuresDir)) {
      if (!statSync(join(featuresDir, id)).isDirectory()) continue;
      const files = Object.fromEntries(
        LOCALES.map((l) => [l, join(featuresDir, id, 'locales', `${l}.json`)]),
      );
      const flat = checkSet(`fonctionnalité ${id}`, files, `features.${id}`, errors, root);
      if (!(`features.${id}.title` in flat))
        errors.push(`fonctionnalité ${id} : clé « title » manquante (libellé du menu)`);
      Object.assign(known, flat);
    }
  }

  for (const file of walk(join(root, 'src'), ['.svelte', '.ts'])) {
    if (file.endsWith('.test.ts')) continue;
    const source = readFileSync(file, 'utf8');
    const rel = relative(root, file);
    for (const [, key] of source.matchAll(/\bt\(\s*['"`]([^'"`$]+)['"`]/g))
      if (!(key in known)) errors.push(`${rel} : clé « ${key} » inconnue`);
    if (file.endsWith('.svelte'))
      for (const text of findHardcodedText(source))
        errors.push(`${rel} : texte en dur « ${text} » (utiliser t('…'))`);
  }
  return errors;
}

const isMain = process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url);
if (isMain) {
  const uiDir = process.argv[2] ?? join(dirname(fileURLToPath(import.meta.url)), '..');
  const errors = checkI18n(uiDir);
  if (errors.length) {
    console.error(`Contrôle i18n : ${errors.length} erreur(s)`);
    for (const err of errors) console.error(`  ✗ ${err}`);
    process.exit(1);
  }
  console.log('Contrôle i18n : OK');
}
