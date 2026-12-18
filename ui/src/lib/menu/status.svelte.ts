/**
 * Fournisseur de statut. Échantillon tant que l'API locale (#14) et les
 * intégrations (Majordome, serveur, PS4) n'existent pas : `setStatus` permet
 * de le remplacer, l'interface ne change pas.
 */
import type { StatusItem } from './status';

const state = $state<{ items: StatusItem[] }>({
  items: [
    { id: 'network', state: 'ok' },
    { id: 'ir', state: 'ok' },
    { id: 'majordome', state: 'unconfigured' },
    { id: 'server', state: 'unconfigured' },
    { id: 'ps4', state: 'unconfigured' },
  ],
});

export const statusItems = (): readonly StatusItem[] => state.items;
export function setStatus(items: StatusItem[]): void {
  state.items = items;
}
