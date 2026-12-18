import type { FeatureDef } from '../../lib/features/types';

/** Accueil MJTV : recherche, catégories, favoris, grille ou liste, « Pour vous » (#7). */
const home: FeatureDef = {
  id: 'home',
  icon: 'M3 11.5 12 4l9 7.5V20a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1z',
  order: 0,
  modes: ['tv'],
  permission: 'everyone',
  page: () => import('./HomePage.svelte'),
};

export default home;
