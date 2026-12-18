<script lang="ts">
  import { t } from '../i18n/index.svelte';
  import { levelOf, visibleStatus } from './status';
  import { statusItems } from './status.svelte';

  const shown = $derived(visibleStatus([...statusItems()]));
</script>

<section class="status" aria-label={t('menu.status.title')}>
  <h2>{t('menu.status.title')}</h2>
  <ul>
    {#each shown as item (item.id)}
      <li>
        <span class="dot {levelOf(item.state)}" aria-hidden="true"></span>
        <span class="name">{t(`menu.status.${item.id}`)}</span>
        <span class="state">{t(`menu.status.state.${item.state}`)}</span>
      </li>
    {/each}
  </ul>
</section>

<style>
  h2 {
    margin: 0 0 0.4em;
    color: var(--text-dim);
    font-size: 0.8em;
    font-weight: 600;
    text-transform: uppercase;
  }
  ul {
    display: flex;
    flex-direction: column;
    gap: 0.35em;
    margin: 0;
    padding: 0;
    list-style: none;
  }
  li {
    display: flex;
    align-items: center;
    gap: 0.6em;
    font-size: 0.9em;
  }
  .name {
    flex: 1;
  }
  .state {
    color: var(--text-dim);
  }
  .dot {
    width: 0.7em;
    height: 0.7em;
    border-radius: 50%;
    background: var(--text-dim);
  }
  .green {
    background: #3ecf6e;
  }
  .orange {
    background: #f0a43a;
  }
  .red {
    background: #ee5b5b;
  }
</style>
