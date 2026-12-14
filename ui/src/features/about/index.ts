import type { FeatureDef } from '../../lib/features/types';

/** « À propos » : fonctionnalité modèle. Copier ce dossier pour en créer une nouvelle. */
const about: FeatureDef = {
  id: 'about',
  label: 'À propos',
  icon: 'M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20zm1 15h-2v-6h2zm0-8h-2V7h2z',
  order: 1000,
  modes: ['tv', 'desktop'],
  permission: 'everyone',
  page: () => import('./AboutPage.svelte'),
};

export default about;
