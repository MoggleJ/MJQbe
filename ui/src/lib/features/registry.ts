import type { FeatureDef, Mode, Permission } from './types';

const RANK: Record<Permission, number> = { everyone: 0, user: 1, admin: 2 };
const ID = /^[a-z0-9]+(-[a-z0-9]+)*$/;

/** Vérifie et trie une liste de fonctionnalités. Lève une erreur si un id est invalide ou en double. */
export function buildRegistry(entries: Record<string, { default: FeatureDef }>): FeatureDef[] {
  const seen = new Set<string>();
  const list: FeatureDef[] = [];
  for (const [path, mod] of Object.entries(entries)) {
    const def = mod.default;
    const folder = path.split('/').at(-2);
    if (!ID.test(def.id)) throw new Error(`Fonctionnalité ${path} : id « ${def.id} » invalide`);
    if (folder !== def.id) throw new Error(`Fonctionnalité ${path} : le dossier doit s'appeler « ${def.id} »`);
    if (seen.has(def.id)) throw new Error(`Fonctionnalité « ${def.id} » en double`);
    seen.add(def.id);
    list.push(def);
  }
  return list.sort((a, b) => a.order - b.order || a.id.localeCompare(b.id));
}

/** Fonctionnalités visibles dans un mode pour une permission donnée. */
export function visibleFeatures(list: FeatureDef[], mode: Mode, permission: Permission): FeatureDef[] {
  return list.filter((f) => f.modes.includes(mode) && RANK[f.permission] <= RANK[permission]);
}

/** Toutes les fonctionnalités de `ui/src/features/*`, découvertes à la compilation. */
export const features: FeatureDef[] = buildRegistry(
  import.meta.glob<{ default: FeatureDef }>('../../features/*/index.ts', { eager: true }),
);
