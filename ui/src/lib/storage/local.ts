/**
 * Petit stockage local des préférences (choix temporaire jusqu'à la base #6
 * et aux comptes #12 : les préférences passeront alors par utilisateur dans
 * SQLite). Ne lève jamais d'exception : sans stockage, la valeur par défaut
 * reste valable pour la session.
 */

const PREFIX = 'mjqbe.';

export function readJson<T>(key: string, fallback: T, valid: (value: unknown) => value is T): T {
  try {
    const raw = globalThis.localStorage?.getItem(PREFIX + key);
    if (raw === null || raw === undefined) return fallback;
    const value: unknown = JSON.parse(raw);
    return valid(value) ? value : fallback;
  } catch {
    return fallback;
  }
}

export function writeJson(key: string, value: unknown): void {
  try {
    globalThis.localStorage?.setItem(PREFIX + key, JSON.stringify(value));
  } catch {
    // Stockage indisponible ou plein : on garde la valeur en mémoire.
  }
}
