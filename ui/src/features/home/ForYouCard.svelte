<script lang="ts">
  import type { CatalogApp, ForYouItem } from '../../lib/catalog/types';
  import { localized } from '../../lib/catalog/types';
  import { locale, t } from '../../lib/i18n/index.svelte';
  import AppLogo from './AppLogo.svelte';

  let { item, app, onopen }: { item: ForYouItem; app: CatalogApp; onopen: (app: CatalogApp) => void } =
    $props();
</script>

<button class="card" data-focusable onclick={() => onopen(app)}>
  <span class="art" style:background={item.art.background}>
    <svg viewBox="0 0 160 90" preserveAspectRatio="xMidYMid slice" aria-hidden="true">
      <path d={item.art.path} fill={item.art.fill} fill-rule="evenodd" />
    </svg>
  </span>
  <span class="meta">
    <AppLogo logo={app.logo} scale={0.5} />
    <span class="app">{localized(app.name, locale())}</span>
    <span class="tag {item.tag}">{t(`features.home.tags.${item.tag}`)}</span>
  </span>
  <span class="title">{localized(item.title, locale())}</span>
</button>

<style>
  .card {
    display: flex;
    flex-direction: column;
    gap: 0.5em;
    min-width: 0;
    padding: 0.7em;
    border: 3px solid transparent;
    border-radius: var(--radius);
    background: var(--surface);
    color: var(--text);
    font: inherit;
    text-align: left;
    cursor: pointer;
    transition: transform 150ms ease-out;
  }
  .card:focus-visible {
    border-color: var(--accent);
    transform: scale(1.04);
  }
  .art {
    display: block;
    overflow: hidden;
    border-radius: calc(var(--radius) * 0.7);
    aspect-ratio: 16 / 7;
  }
  .art svg {
    display: block;
    width: 100%;
    height: 100%;
  }
  .meta {
    display: flex;
    align-items: center;
    gap: 0.5em;
    font-size: 0.85em;
    color: var(--text-dim);
  }
  .app {
    flex-grow: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .tag {
    flex-shrink: 0;
    white-space: nowrap;
    padding: 0.15em 0.5em;
    border-radius: 6px;
    color: var(--on-accent, #0e1116);
    font-weight: 600;
    background: var(--accent);
  }
  .tag.live {
    background: #ff7a7a;
  }
  .tag.old {
    background: #c792ea;
  }
  .title {
    overflow: hidden;
    font-weight: 600;
    line-height: 1.3;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
