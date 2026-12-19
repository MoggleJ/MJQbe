<script lang="ts">
  import { t } from '../../lib/i18n/index.svelte';
  import RemoteSetup from '../../lib/remote/RemoteSetup.svelte';
  import { wizardApi } from '../../lib/wizard';

  let relaunching = $state(false);

  // Relance de l'assistant : sera réservée à l'admin avec les comptes (#12, #19).
  async function relaunch() {
    relaunching = true;
    await wizardApi.setDone(false).catch(() => undefined);
    location.reload();
  }
</script>

<RemoteSetup />

<p class="relaunch">
  <button data-focusable disabled={relaunching} onclick={relaunch}>{t('wizard.relaunch')}</button>
</p>

<style>
  .relaunch {
    margin-top: 3em;
  }
  button {
    min-height: 44px;
    padding: 0.7em 1.4em;
    border: 0;
    border-radius: var(--radius);
    background: var(--surface-hi);
    color: var(--text);
    font: inherit;
    cursor: pointer;
  }
</style>
