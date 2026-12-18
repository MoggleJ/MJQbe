<script lang="ts">
  import { onMount } from 'svelte';
  import { locale, t } from '../../lib/i18n/index.svelte';
  import { REFRESH_MS, fetchHealth, formatKib, formatPercent, formatTemperature, type Health, type Level } from './health';

  let health = $state<Health | null>(null);
  let failed = $state(false);

  async function refresh() {
    try {
      health = await fetchHealth();
      failed = false;
    } catch {
      failed = true;
    }
  }

  onMount(() => {
    void refresh();
    // Pas de relevé quand la page est cachée : coût nul en arrière-plan.
    const timer = setInterval(() => {
      if (document.visibilityState === 'visible') void refresh();
    }, REFRESH_MS);
    return () => clearInterval(timer);
  });

  const label = (level: Level) => t(`features.supervision.level.${level}`);
</script>

<section>
  <h1>{t('features.supervision.heading')}</h1>

  {#if failed && !health}
    <p class="dim">{t('features.supervision.unavailable')}</p>
  {:else if !health}
    <p class="dim">{t('features.supervision.loading')}</p>
  {:else}
    <div class="grid">
      <article class={health.memory.level}>
        <h2>{t('features.supervision.memory')}</h2>
        <p class="big">{formatPercent(health.memory.used_percent, locale())}</p>
        <p class="dim">
          {formatKib(health.memory.used_kib, locale())} / {formatKib(health.memory.total_kib, locale())}
        </p>
        <p class="badge">{label(health.memory.level)}</p>
      </article>

      <article class={health.cpu.level}>
        <h2>{t('features.supervision.cpu')}</h2>
        <p class="big">{formatPercent(health.cpu.value, locale())}</p>
        <p class="badge">{label(health.cpu.level)}</p>
      </article>

      {#if health.temperature}
        <article class={health.temperature.level}>
          <h2>{t('features.supervision.temperature')}</h2>
          <p class="big">{formatTemperature(health.temperature.value, locale())}</p>
          <p class="badge">{label(health.temperature.level)}</p>
        </article>
      {/if}

      {#if health.disk}
        <article class={health.disk.level}>
          <h2>{t('features.supervision.disk')}</h2>
          <p class="big">{formatPercent(health.disk.used_percent, locale())}</p>
          <p class="dim">
            {formatKib(health.disk.used_kib, locale())} / {formatKib(health.disk.total_kib, locale())}
          </p>
          <p class="badge">{label(health.disk.level)}</p>
        </article>
      {/if}
    </div>

    <h2>{t('features.supervision.services')}</h2>
    <ul>
      {#each health.services as service (service.name)}
        <li class={service.level}>
          <span>{service.name}</span>
          <span class="badge">{t(`features.supervision.state.${service.state}`)}</span>
        </li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  h1 {
    margin: 0 0 1em;
    font-size: 2em;
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
    gap: 1em;
    margin-bottom: 2em;
  }
  article,
  li {
    padding: 1em 1.2em;
    border-radius: var(--radius);
    background: var(--surface);
    border-left: 6px solid var(--ok);
  }
  article h2 {
    margin: 0;
    font-size: 1em;
    color: var(--text-dim);
  }
  .big {
    margin: 0.2em 0;
    font-size: 2.2em;
    font-weight: 700;
  }
  .dim {
    margin: 0;
    color: var(--text-dim);
  }
  ul {
    display: grid;
    gap: 0.6em;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    justify-content: space-between;
  }
  .badge {
    margin: 0.4em 0 0;
    font-weight: 600;
  }
  li .badge {
    margin: 0;
  }
  .warn {
    border-left-color: var(--warn);
  }
  .crit {
    border-left-color: var(--crit);
  }
</style>
