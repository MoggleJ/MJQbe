/**
 * Statut « Connecté » : réseau, IR, Majordome, serveur maison, PS4.
 * Règle de Jade : un indicateur d'un élément non configuré est masqué ; vert
 * si tout va bien, rouge si injoignable, orange pour un avertissement.
 */
export type StatusId = 'network' | 'ir' | 'majordome' | 'server' | 'ps4';
export type StatusState = 'ok' | 'warning' | 'error' | 'unconfigured';

export interface StatusItem {
  id: StatusId;
  state: StatusState;
  /** Détail facultatif (ex. version, dernière vérification), déjà traduit. */
  detail?: string;
}

/** Ordre d'affichage, et éléments toujours présents (réseau, IR) même sans configuration. */
export const STATUS_ORDER: StatusId[] = ['network', 'ir', 'majordome', 'server', 'ps4'];
const OPTIONAL: ReadonlySet<StatusId> = new Set(['majordome', 'server', 'ps4']);

/** Éléments à afficher : les optionnels non configurés disparaissent. */
export function visibleStatus(items: StatusItem[]): StatusItem[] {
  return STATUS_ORDER.flatMap((id) => {
    const item = items.find((i) => i.id === id);
    if (!item) return [];
    return OPTIONAL.has(id) && item.state === 'unconfigured' ? [] : [item];
  });
}

/** Couleur de pastille : jamais la couleur seule, le texte d'état l'accompagne. */
export function levelOf(state: StatusState): 'green' | 'orange' | 'red' | 'grey' {
  return { ok: 'green', warning: 'orange', error: 'red', unconfigured: 'grey' }[state] as
    | 'green'
    | 'orange'
    | 'red'
    | 'grey';
}

/** État global : le pire des éléments visibles. */
export function overall(items: StatusItem[]): StatusState {
  const shown = visibleStatus(items);
  if (shown.some((i) => i.state === 'error')) return 'error';
  if (shown.some((i) => i.state === 'warning')) return 'warning';
  return 'ok';
}
