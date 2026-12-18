<script lang="ts">
  import { features, visibleFeatures } from '../../lib/features/registry';
  import type { FeatureDef } from '../../lib/features/types';
  import { t } from '../../lib/i18n/index.svelte';
  import SideMenu, { type MenuTarget } from '../../lib/menu/SideMenu.svelte';
  import { closeMenu } from '../../lib/menu/menu.svelte';
  import { onRemote, startNavigation } from '../../lib/nav';

  // Les sessions arrivent avec #12 : d'ici là, profil « tout le monde ».
  const menu = visibleFeatures(features, 'tv', 'everyone');

  let current = $state<FeatureDef | undefined>(menu[0]);

  // Bureau, admin, Paramètres et Profil arrivent avec #12, #18 et MJDesktop :
  // d'ici là, ces entrées ramènent à l'accueil (choix temporaire, voir docs).
  function select(target: MenuTarget | FeatureDef) {
    current = typeof target === 'string' ? menu[0] : target;
  }

  // Une seule écoute clavier/télécommande pour toute la TV (#8). La touche
  // Accueil ramène à la première page (l'accueil MJTV), d'où que l'on soit.
  $effect(() => {
    const stop = startNavigation();
    const offHome = onRemote('home', () => {
      // Déjà sur l'accueil : la page gère elle-même Accueil (retour en haut).
      closeMenu();
      if (current === menu[0]) return false;
      current = menu[0];
    });
    return () => {
      offHome();
      stop();
    };
  });
</script>

<div class="shell">
  <main>
    {#if current}
      {#await current.page() then { default: Page }}
        <Page />
      {/await}
    {/if}
  </main>
  <SideMenu onselect={select} />
</div>

<style>
  .shell {
    display: grid;
    grid-template-columns: 1fr;
    height: 100%;
  }
  main {
    padding: 3em;
    overflow: auto;
  }
</style>
