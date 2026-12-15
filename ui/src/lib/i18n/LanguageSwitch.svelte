<script lang="ts">
  import { LOCALES, locale, setLocale, t } from './index.svelte';
</script>

<div class="switch" role="group" aria-label={t('language.label')}>
  {#each LOCALES as code (code)}
    <button
      data-focusable
      class:active={locale() === code}
      aria-pressed={locale() === code}
      onclick={() => setLocale(code)}
    >
      {code.toUpperCase()}
    </button>
  {/each}
</div>

<style>
  .switch {
    display: flex;
    gap: 0.4em;
    margin-top: auto;
  }
  button {
    flex: 1;
    padding: 0.6em;
    border: 0;
    border-radius: var(--radius);
    background: transparent;
    color: var(--text);
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  button:hover,
  button.active {
    background: var(--surface-hi);
  }
  button.active {
    color: var(--focus);
  }
</style>
