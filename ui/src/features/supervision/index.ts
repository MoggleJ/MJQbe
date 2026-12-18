import type { FeatureDef } from '../../lib/features/types';

/** Supervision système : santé du hub (admin, mode bureau). */
const supervision: FeatureDef = {
  id: 'supervision',
  icon: 'M3 13h2l2-6 4 12 3-9 2 3h5v-2h-4l-3-5-3 9-3-9-2 7H3z',
  order: 900,
  modes: ['desktop'],
  permission: 'admin',
  page: () => import('./SupervisionPage.svelte'),
};

export default supervision;
