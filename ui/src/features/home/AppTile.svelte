<script lang="ts">
  import type { CatalogApp } from '../../lib/catalog/types';
  import { localized } from '../../lib/catalog/types';
  import { locale, t } from '../../lib/i18n/index.svelte';
  import AppLogo from './AppLogo.svelte';

  let {
    app,
    favorite,
    layout,
    big = false,
    category = '',
    onselect,
    onopen,
  }: {
    app: CatalogApp;
    favorite: boolean;
    layout: 'grid' | 'list';
    big?: boolean;
    category?: string;
    onselect: (app: CatalogApp) => void;
    onopen: (app: CatalogApp) => void;
  } = $props();

  const name = $derived(localized(app.name, locale()));
</script>

<button
  class="tile {layout}"
  class:big
  data-focusable
  data-app={app.id}
  onfocus={() => onselect(app)}
  onclick={() => onopen(app)}
>
  <AppLogo logo={app.logo} scale={big ? 1.2 : 1} />
  <span class="name">{name}</span>
  {#if layout === 'list' && category}
    <span class="category">{category}</span>
  {/if}
  {#if favorite}
    <svg class="star" viewBox="0 0 24 24" role="img" aria-label={t('features.home.favorites.badge')}>
      <path d="m12 3 2.7 5.6 6.1.9-4.4 4.3 1 6.1L12 17l-5.4 2.9 1-6.1L3.2 9.5l6.1-.9z" />
    </svg>
  {/if}
</button>

<style>
  .tile {
    position: relative;
    display: flex;
    align-items: center;
    gap: 0.6em;
    min-width: 0;
    border: 3px solid transparent;
    border-radius: var(--radius);
    background: var(--surface);
    color: var(--text);
    font: inherit;
    cursor: pointer;
    transition:
      transform 150ms ease-out,
      border-color 150ms;
  }
  .grid {
    flex-direction: column;
    justify-content: center;
    padding: 0.9em 0.5em 0.7em;
    min-height: calc(var(--icon-size, 48px) * 2.1);
  }
  .grid.big {
    min-height: calc(var(--icon-size, 48px) * 2.6);
  }
  .list {
    padding: 0.5em 1em;
    text-align: left;
  }
  .tile:hover,
  .tile:focus-visible {
    border-color: var(--accent);
  }
  .tile:focus-visible {
    outline: 3px solid var(--focus);
    outline-offset: 2px;
    transform: scale(1.06);
    z-index: 1;
  }
  .list:focus-visible {
    transform: scale(1.02);
  }
  .name {
    max-width: 100%;
    overflow: hidden;
    font-weight: 600;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .big .name {
    font-size: 1.1em;
  }
  .list .name {
    flex-grow: 1;
  }
  .category {
    color: var(--text-dim);
    font-size: 0.9em;
  }
  .star {
    width: 1em;
    height: 1em;
    fill: var(--accent);
  }
  .grid .star {
    position: absolute;
    top: 0.5em;
    right: 0.5em;
  }
</style>
