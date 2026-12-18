<script lang="ts">
  import { locale, t } from '../i18n/index.svelte';
  import { minutesAgo, type Ps4Status } from './ps4';

  interface Props {
    ps4: Ps4Status;
    /** Heure courante, en secondes Unix (injectable pour les tests). */
    now?: number;
  }
  let { ps4, now = Math.floor(Date.now() / 1000) }: Props = $props();

  const unknown = $derived(t('ps4.unknown'));
</script>

<article class={ps4.level} aria-label={t('ps4.title')}>
  <h2>{ps4.host_name || t('ps4.title')}</h2>
  <p class="power">{t(`ps4.power.${ps4.power}`)}</p>
  {#if ps4.running_app}
    <p>{t('ps4.running', { name: ps4.running_app.name })}</p>
  {/if}

  <dl>
    <dt>{t('ps4.installed')}</dt>
    <dd>{ps4.system_version ?? unknown}</dd>
    <dt>{t('ps4.latest')}</dt>
    <dd>{ps4.latest_version} <span class="dim">({t(`ps4.source.${ps4.latest_source}`)})</span></dd>
    <dt>{t('ps4.checked')}</dt>
    <dd lang={locale()}>{t('ps4.minutes_ago', { minutes: minutesAgo(ps4.checked_at, now) })}</dd>
  </dl>

  <p class="badge">{t(`ps4.update.${ps4.update}`)}</p>
</article>

<style>
  article {
    padding: 1.2em 1.4em;
    border-radius: var(--radius);
    background: var(--surface);
    border-left: 6px solid #3ecf6e;
  }
  article.warn {
    border-left-color: #f0a43a;
  }
  article.crit {
    border-left-color: #ee5b5b;
  }
  h2 {
    margin: 0;
  }
  .power,
  .dim {
    color: var(--text-dim);
  }
  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 0.3em 1em;
    margin: 1em 0;
  }
  dt {
    color: var(--text-dim);
  }
  dd {
    margin: 0;
  }
  .badge {
    margin: 0;
    font-weight: 700;
  }
</style>
