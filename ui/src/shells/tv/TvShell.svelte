<script lang="ts">
  import { features, visibleFeatures } from '../../lib/features/registry';
  import type { FeatureDef } from '../../lib/features/types';
  import { t } from '../../lib/i18n/index.svelte';
  import LanguageSwitch from '../../lib/i18n/LanguageSwitch.svelte';
  import { onRemote, startNavigation } from '../../lib/nav';

  // Les sessions arrivent avec #12 : d'ici là, profil « tout le monde ».
  const menu = visibleFeatures(features, 'tv', 'everyone');

  let current = $state<FeatureDef | undefined>(menu[0]);

  // Une seule écoute clavier/télécommande pour toute la TV (#8). La touche
  // Accueil ramène à la première page (l'accueil MJTV), d'où que l'on soit.
  $effect(() => {
    const stop = startNavigation();
    const offHome = onRemote('home', () => {
      // Déjà sur l'accueil : la page gère elle-même Accueil (retour en haut).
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
  <nav aria-label={t('nav.menu')}>
    <div class="brand">
      <img src="/logo.svg" alt="" width="40" height="40" />
      <span>MJQbe</span>
    </div>
    {#each menu as feature (feature.id)}
      <button
        class:active={current?.id === feature.id}
        data-focusable
        onclick={() => (current = feature)}
      >
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d={feature.icon} /></svg>
        {t(`features.${feature.id}.title`)}
      </button>
    {/each}
    <LanguageSwitch />
  </nav>

  <main>
    {#if current}
      {#await current.page() then { default: Page }}
        <Page />
      {/await}
    {/if}
  </main>
</div>

<style>
  .shell {
    display: grid;
    grid-template-columns: 280px 1fr;
    height: 100%;
  }
  nav {
    display: flex;
    flex-direction: column;
    gap: 0.4em;
    padding: 1.2em;
    background: var(--surface);
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 0.6em;
    margin-bottom: 1em;
    font-size: 1.4em;
    font-weight: 700;
  }
  button {
    display: flex;
    align-items: center;
    gap: 0.7em;
    padding: 0.8em 1em;
    border: 0;
    border-radius: var(--radius);
    background: transparent;
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
    transition: background-color 120ms;
  }
  button:hover,
  button.active {
    background: var(--surface-hi);
  }
  svg {
    width: 1.4em;
    height: 1.4em;
    fill: var(--accent);
  }
  main {
    padding: 3em;
    overflow: auto;
  }
</style>
