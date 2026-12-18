import type { FeatureDef } from '../../lib/features/types';

/**
 * Réglage de la télécommande. Page autonome dans le menu en attendant la
 * section « Télécommande » de Paramètres (#18).
 */
const remote: FeatureDef = {
  id: 'remote',
  // Manette : tracé simple 24×24.
  icon: 'M17 2H7a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V4a2 2 0 0 0-2-2zm-5 3a1.5 1.5 0 1 1 0 3 1.5 1.5 0 0 1 0-3zM9 11h6v2H9zm0 4h6v2H9z',
  order: 900,
  modes: ['tv'],
  permission: 'everyone',
  page: () => import('./RemotePage.svelte'),
  settings: () => import('./RemotePage.svelte'),
};

export default remote;
