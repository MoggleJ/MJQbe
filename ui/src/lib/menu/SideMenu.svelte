<script lang="ts" module>
  export type MenuTarget = 'tv' | 'desktop' | 'admin' | 'settings' | 'profile';
</script>

<script lang="ts">
  import { tick } from 'svelte';
  import { features, visibleFeatures } from '../features/registry';
  import type { FeatureDef, Permission } from '../features/types';
  import { locale, t } from '../i18n/index.svelte';
  import { focusFirst, onRemote } from '../nav';
  import { closeMenu, menuOpen } from './menu.svelte';
  import StatusZone from './StatusZone.svelte';
  import TipZone from './TipZone.svelte';

  interface Props {
    permission?: Permission;
    onselect: (target: MenuTarget | FeatureDef) => void;
  }
  let { permission = 'everyone', onselect }: Props = $props();

  const ICONS: Record<MenuTarget, string> = {
    tv: 'M3 5h18v11H3zM8 20h8',
    desktop: 'M3 4h18v12H3zM8 20h8M12 16v4',
    admin: 'M12 3l8 3v6c0 5-3.5 8-8 9-4.5-1-8-4-8-9V6z',
    settings: 'M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8zM12 2v3M12 19v3M2 12h3M19 12h3',
    profile: 'M12 4a4 4 0 1 0 0 8 4 4 0 0 0 0-8zM4 21c0-4 3.5-6 8-6s8 2 8 6',
  };
  const entries = $derived<MenuTarget[]>(
    (['tv', 'desktop', 'admin', 'settings', 'profile'] as MenuTarget[]).filter(
      (id) => id !== 'admin' || permission === 'admin',
    ),
  );
  // Fonctionnalités ajoutées par le registre (À propos, Ma conso…), hors accueil.
  const extra = $derived(visibleFeatures(features, 'tv', permission).filter((f) => f.id !== 'home'));

  let now = $state(new Date());
  const clock = $derived(
    new Intl.DateTimeFormat(locale(), { hour: '2-digit', minute: '2-digit' }).format(now),
  );

  $effect(() => {
    if (!menuOpen()) return;
    const timer = setInterval(() => (now = new Date()), 15_000);
    const offBack = onRemote('back', () => {
      closeMenu();
    });
    tick().then(() => focusFirst());
    return () => {
      clearInterval(timer);
      offBack();
    };
  });

  function pick(target: MenuTarget | FeatureDef) {
    closeMenu();
    onselect(target);
  }
</script>

{#if menuOpen()}
  <button class="scrim" tabindex="-1" aria-label={t('menu.close')} onclick={closeMenu}></button>
  <nav class="drawer" data-nav-trap aria-label={t('nav.menu')}>
    <div class="brand">
      <img src="/logo.svg" alt="" width="36" height="36" />
      <span>MJQbe</span>
      <time class="clock" aria-label={t('menu.clock')}>{clock}</time>
    </div>

    <div class="items" data-nav-section>
      {#each entries as id, i (id)}
        <button data-focusable data-nav-autofocus={i === 0 ? '' : undefined} onclick={() => pick(id)}>
          <svg viewBox="0 0 24 24" aria-hidden="true"><path d={ICONS[id]} /></svg>
          {t(`menu.${id}`)}
        </button>
      {/each}
      {#each extra as feature (feature.id)}
        <button data-focusable onclick={() => pick(feature)}>
          <svg class="fill" viewBox="0 0 24 24" aria-hidden="true"><path d={feature.icon} /></svg>
          {t(`features.${feature.id}.title`)}
        </button>
      {/each}
    </div>

    <StatusZone />
    <TipZone />
  </nav>
{/if}

<style>
  .scrim {
    position: fixed;
    inset: 0;
    border: 0;
    background: rgb(0 0 0 / 0.5);
    animation: fade 160ms;
  }
  .drawer {
    position: fixed;
    inset: 0 auto 0 0;
    display: flex;
    flex-direction: column;
    gap: 1em;
    width: min(22em, 90vw);
    padding: 1.2em;
    background: var(--surface);
    animation: slide 180ms ease-out;
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 0.6em;
    font-size: 1.3em;
    font-weight: 700;
  }
  .clock {
    margin-left: auto;
    font-variant-numeric: tabular-nums;
    color: var(--text-dim);
  }
  .items {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 0.3em;
    min-height: 0;
    overflow-y: auto;
  }
  .items button {
    display: flex;
    align-items: center;
    gap: 0.7em;
    padding: 0.75em 1em;
    border: 0;
    border-radius: var(--radius);
    background: transparent;
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
  }
  .items button:hover {
    background: var(--surface-hi);
  }
  svg {
    width: 1.4em;
    height: 1.4em;
    fill: none;
    stroke: var(--accent);
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  svg.fill {
    fill: var(--accent);
    stroke: none;
  }
  @keyframes slide {
    from {
      transform: translateX(-100%);
    }
  }
  @keyframes fade {
    from {
      opacity: 0;
    }
  }
</style>
