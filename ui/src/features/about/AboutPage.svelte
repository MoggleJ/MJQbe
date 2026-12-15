<script lang="ts">
  import { t } from '../../lib/i18n/index.svelte';

  const version = __APP_VERSION__;
</script>

<section>
  <h1>MJQbe</h1>
  <p>{t('app.tagline')}</p>
  <p class="dim">{t('app.version', { version })}</p>
</section>

<style>
  h1 {
    margin: 0 0 0.5em;
    font-size: 2.2em;
  }
  .dim {
    color: var(--text-dim);
  }
</style>
