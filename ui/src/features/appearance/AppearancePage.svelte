<script lang="ts">
  import { t } from '../../lib/i18n/index.svelte';
  import { appearance, setAppearance, resetAppearance } from '../../lib/appearance/state.svelte';
  import { THEMES, THEME_SWATCH, TEXT_SIZES } from '../../lib/appearance/themes';

  const sizeKey = { s: 'sizeS', m: 'sizeM', l: 'sizeL', xl: 'sizeXL' } as const;
  const icons = ['s', 'm', 'l'] as const;
  const layouts = ['grid', 'list'] as const;
  const a = appearance();
</script>

<section>
  <h1>{t('features.appearance.title')}</h1>

  <h2 id="h-theme">{t('features.appearance.theme')}</h2>
  <div class="themes" role="radiogroup" aria-labelledby="h-theme">
    {#each THEMES as theme (theme)}
      <button
        class="theme"
        role="radio"
        aria-checked={a.theme === theme}
        data-focusable
        onclick={() => setAppearance({ theme })}
      >
        <span class="swatch" style:background={THEME_SWATCH[theme][0]}>
          <i style:background={THEME_SWATCH[theme][1]}></i>
          <i style:background={THEME_SWATCH[theme][2]}></i>
        </span>
        {t(`features.appearance.themes.${theme}`)}
      </button>
    {/each}
  </div>

  <h2 id="h-text">{t('features.appearance.textSize')}</h2>
  <div class="row" role="radiogroup" aria-labelledby="h-text">
    {#each TEXT_SIZES as size (size)}
      <button
        role="radio"
        aria-checked={a.textSize === size}
        data-focusable
        onclick={() => setAppearance({ textSize: size })}
      >
        {t(`features.appearance.${sizeKey[size]}`)}
      </button>
    {/each}
  </div>

  <h2 id="h-icon">{t('features.appearance.iconSize')}</h2>
  <div class="row" role="radiogroup" aria-labelledby="h-icon">
    {#each icons as size (size)}
      <button
        role="radio"
        aria-checked={a.iconSize === size}
        data-focusable
        onclick={() => setAppearance({ iconSize: size })}
      >
        {t(`features.appearance.${sizeKey[size]}`)}
      </button>
    {/each}
  </div>

  <h2 id="h-layout">{t('features.appearance.layout')}</h2>
  <div class="row" role="radiogroup" aria-labelledby="h-layout">
    {#each layouts as layout (layout)}
      <button
        role="radio"
        aria-checked={a.layout === layout}
        data-focusable
        onclick={() => setAppearance({ layout })}
      >
        {t(`features.appearance.${layout}`)}
      </button>
    {/each}
  </div>

  <p><button class="reset" data-focusable onclick={resetAppearance}>{t('features.appearance.reset')}</button></p>
</section>

<style>
  h1 {
    margin: 0 0 0.6em;
    font-size: 2em;
  }
  h2 {
    margin: 1.4em 0 0.5em;
    font-size: 1.1em;
    color: var(--text-dim);
    font-weight: 600;
  }
  .themes {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(10em, 1fr));
    gap: 0.8em;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 0.6em;
  }
  button {
    padding: 0.7em 1.2em;
    border: 2px solid transparent;
    border-radius: var(--radius);
    background: var(--surface);
    color: var(--text);
    font: inherit;
    cursor: pointer;
  }
  button:hover {
    background: var(--surface-hi);
  }
  button[aria-checked='true'] {
    border-color: var(--accent);
    background: var(--surface-hi);
  }
  .theme {
    display: flex;
    flex-direction: column;
    gap: 0.5em;
    align-items: stretch;
    text-align: center;
  }
  .swatch {
    display: flex;
    gap: 0.4em;
    padding: 0.5em;
    height: 3em;
    border-radius: 8px;
    border: 1px solid var(--surface-hi);
  }
  .swatch i {
    flex: 1;
    border-radius: 5px;
  }
  .reset {
    background: transparent;
    border-color: var(--surface-hi);
    margin-top: 1.5em;
  }
</style>
