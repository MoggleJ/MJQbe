<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { appearance } from '../../lib/appearance/state.svelte';
  import {
    ALL,
    FAVORITES,
    favoriteApps,
    filterByCategory,
    searchApps,
  } from '../../lib/catalog/filter';
  import { SAMPLE_FOR_YOU } from '../../lib/catalog/sample';
  import {
    apps,
    categories,
    favorites,
    isFavorite,
    loadCatalog,
    toggleFav,
  } from '../../lib/catalog/store.svelte';
  import { localized, type CatalogApp } from '../../lib/catalog/types';
  import { locale, t } from '../../lib/i18n/index.svelte';
  import { launchApp } from '../../lib/launcher';
  import { focusFirst, onRemote } from '../../lib/nav';
  import MenuButton from '../../lib/menu/MenuButton.svelte';
  import AppLogo from './AppLogo.svelte';
  import AppTile from './AppTile.svelte';
  import ForYouCard from './ForYouCard.svelte';

  let query = $state('');
  let filter = $state(ALL);
  let selectedId = $state<string | null>(null);
  /** App en cours d'ouverture quand aucun lanceur n'est installé (#9). */
  let opening = $state<CatalogApp | null>(null);
  let root: HTMLElement;

  const searching = $derived(query.trim() !== '');
  const all = $derived(apps());
  const cats = $derived(categories());
  const shown = $derived(searching ? searchApps(all, query) : filterByCategory(all, filter, favorites()));
  const favs = $derived(favoriteApps(all, favorites()));
  const selected = $derived(all.find((a) => a.id === selectedId) ?? null);
  const layout = $derived(appearance().layout);
  const forYou = $derived(
    SAMPLE_FOR_YOU.map((item) => ({ item, app: all.find((a) => a.id === item.appId) })).filter(
      (x): x is { item: (typeof SAMPLE_FOR_YOU)[number]; app: CatalogApp } => !!x.app,
    ),
  );
  const gridTitle = $derived.by(() => {
    if (searching) return t('features.home.search.results');
    if (filter === ALL) return t('features.home.sections.allApps');
    if (filter === FAVORITES) return t('features.home.sections.favorites');
    const cat = cats.find((c) => c.id === filter);
    return cat ? localized(cat.name, locale()) : '';
  });

  function categoryName(app: CatalogApp): string {
    const cat = cats.find((c) => c.id === app.category);
    return cat ? localized(cat.name, locale()) : t('features.home.uncategorized');
  }

  async function open(app: CatalogApp) {
    selectedId = app.id;
    const launched = await launchApp(app);
    if (!launched) {
      opening = app;
      await tick();
      focusFirst(root);
    }
  }

  async function closeOpening() {
    const id = opening?.id;
    opening = null;
    await tick();
    const tile = root.querySelector<HTMLElement>(`[data-app="${id}"]`);
    if (tile) tile.focus();
    else focusFirst(root);
  }

  /** Accueil : retour en haut de l'accueil, recherche et filtre remis à zéro. */
  async function reset() {
    opening = null;
    query = '';
    filter = ALL;
    await tick();
    root.scrollTop = 0;
    focusFirst(root);
  }

  onMount(() => {
    loadCatalog().then(async () => {
      await tick();
      focusFirst(root);
    });
    const offHome = onRemote('home', () => {
      reset();
    });
    const offBack = onRemote('back', () => {
      if (opening) closeOpening();
      else if (searching) {
        query = '';
        root.querySelector<HTMLElement>('input[type="search"]')?.focus();
      } else if (filter !== ALL) filter = ALL;
      else return false;
    });
    return () => {
      offHome();
      offBack();
    };
  });
</script>

<div class="home" bind:this={root}>
  <header data-nav-section>
    <MenuButton />
    <span class="brand">MJTV</span>
    <label class="search">
      <svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="11" cy="11" r="7" /><path d="m20 20-4-4" /></svg>
      <span class="sr">{t('features.home.search.label')}</span>
      <input
        type="search"
        data-focusable
        data-nav-autofocus
        bind:value={query}
        placeholder={t('features.home.search.placeholder')}
        autocomplete="off"
        spellcheck="false"
      />
    </label>
  </header>

  <div class="scroll" data-nav-section>
    {#if !searching}
      <div class="chips" role="group" aria-label={t('features.home.filter.label')}>
        <button data-focusable class:on={filter === ALL} aria-pressed={filter === ALL} onclick={() => (filter = ALL)}>
          {t('features.home.filter.all')}
        </button>
        <button
          data-focusable
          class:on={filter === FAVORITES}
          aria-pressed={filter === FAVORITES}
          onclick={() => (filter = FAVORITES)}
        >
          {t('features.home.filter.favorites')}
        </button>
        {#each cats as cat (cat.id)}
          <button
            data-focusable
            class:on={filter === cat.id}
            aria-pressed={filter === cat.id}
            onclick={() => (filter = cat.id)}
          >
            {localized(cat.name, locale())}
          </button>
        {/each}
      </div>
    {/if}

    {#if !searching && filter === ALL}
      <section>
        <h2>{t('features.home.sections.favorites')}</h2>
        {#if favs.length}
          <div class="row favs">
            {#each favs as app (app.id)}
              <AppTile {app} favorite layout="grid" big onselect={(a) => (selectedId = a.id)} onopen={open} />
            {/each}
          </div>
        {:else}
          <p class="dim">{t('features.home.favorites.empty')}</p>
        {/if}
      </section>
    {/if}

    <section>
      <h2>{gridTitle}</h2>
      {#if shown.length}
        <div class={layout === 'list' ? 'list' : 'grid'}>
          {#each shown as app (app.id)}
            <AppTile
              {app}
              {layout}
              favorite={isFavorite(app.id)}
              category={categoryName(app)}
              onselect={(a) => (selectedId = a.id)}
              onopen={open}
            />
          {/each}
        </div>
      {:else}
        <p class="dim">
          {searching || filter !== FAVORITES ? t('features.home.search.none') : t('features.home.favorites.empty')}
        </p>
      {/if}
    </section>

    {#if !searching && filter === ALL && forYou.length}
      <section>
        <h2>
          {t('features.home.sections.forYou')}
          <small>{t('features.home.sections.forYouNote')}</small>
        </h2>
        <div class="row news">
          {#each forYou as { item, app } (item.id)}
            <ForYouCard {item} {app} onopen={open} />
          {/each}
        </div>
      </section>
    {/if}
  </div>

  <footer data-nav-section aria-label={t('features.home.actions.bar')}>
    {#if selected}
      <span class="selected">{localized(selected.name, locale())}</span>
      <button class="primary" data-focusable onclick={() => open(selected)}>{t('features.home.actions.open')}</button>
      <button data-focusable onclick={() => toggleFav(selected.id)}>
        ★ {isFavorite(selected.id) ? t('features.home.favorites.remove') : t('features.home.favorites.add')}
      </button>
    {:else}
      <span class="dim">{t('features.home.actions.noneSelected')}</span>
    {/if}
  </footer>

  {#if opening}
    <div class="opening" data-nav-trap role="dialog" aria-modal="true" aria-label={localized(opening.name, locale())}>
      <AppLogo logo={opening.logo} scale={2} />
      <p class="big">{t('features.home.launch.opening', { name: localized(opening.name, locale()) })}</p>
      <p class="dim">{t('features.home.launch.notReady')}</p>
      <button data-focusable data-nav-autofocus onclick={closeOpening}>⌂ {t('features.home.launch.back')}</button>
    </div>
  {/if}
</div>

<style>
  .home {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 1em;
    height: 100%;
    min-height: 0;
  }
  header {
    display: flex;
    align-items: center;
    gap: 1.2em;
  }
  .brand {
    font-size: 1.5em;
    font-weight: 700;
    letter-spacing: 0.03em;
  }
  .search {
    display: flex;
    flex: 1 1 auto;
    align-items: center;
    gap: 0.6em;
    max-width: 40em;
    padding: 0 1.1em;
    border: 2px solid var(--surface-hi);
    border-radius: 999px;
    background: var(--surface);
  }
  .search:focus-within {
    border-color: var(--accent);
  }
  .search svg {
    width: 1.3em;
    height: 1.3em;
    flex-shrink: 0;
    fill: none;
    stroke: var(--text-dim);
    stroke-width: 2;
  }
  .search input {
    flex-grow: 1;
    min-width: 0;
    height: 2.8em;
    border: 0;
    background: transparent;
    color: var(--text);
    font: inherit;
    font-size: 1.15em;
  }
  .search input:focus-visible {
    outline: none;
  }
  .sr {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
  .scroll {
    display: flex;
    flex: 1 1 0;
    flex-direction: column;
    gap: 1.4em;
    min-height: 0;
    margin: -8px;
    padding: 8px;
    overflow-y: auto;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 0.6em;
  }
  .chips button,
  footer button,
  .opening button {
    min-height: 2.5em;
    padding: 0 1.2em;
    border: 1px solid var(--surface-hi);
    border-radius: 999px;
    background: var(--surface);
    color: var(--text);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  .chips button.on,
  footer button.primary {
    border-color: var(--accent);
    background: var(--accent);
    color: var(--on-accent, #0e1116);
  }
  section {
    display: flex;
    flex-direction: column;
    gap: 0.7em;
  }
  h2 {
    display: flex;
    align-items: baseline;
    gap: 0.8em;
    margin: 0;
    color: var(--text-dim);
    font-size: 1.15em;
    font-weight: 600;
  }
  h2 small {
    font-size: 0.7em;
    font-weight: 400;
  }
  .row {
    display: grid;
    gap: 1em;
  }
  .favs {
    grid-template-columns: repeat(auto-fill, minmax(calc(var(--icon-size, 48px) * 3.6), 1fr));
  }
  .news {
    grid-template-columns: repeat(auto-fill, minmax(15em, 1fr));
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(calc(var(--icon-size, 48px) * 2.8), 1fr));
    gap: 1em;
  }
  .list {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(18em, 1fr));
    gap: 0.6em;
  }
  .dim {
    margin: 0;
    color: var(--text-dim);
  }
  footer {
    display: flex;
    flex-shrink: 0;
    align-items: center;
    gap: 0.8em;
    min-height: 3.2em;
    padding-top: 0.8em;
    border-top: 1px solid var(--surface-hi);
  }
  .selected {
    min-width: 6em;
    font-weight: 600;
  }
  .opening {
    position: fixed;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 1em;
    background: var(--bg);
    text-align: center;
    z-index: 10;
  }
  .opening .big {
    margin: 0;
    font-size: 1.6em;
    font-weight: 600;
  }
</style>
