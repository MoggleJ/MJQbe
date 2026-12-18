<script lang="ts">
  import { onMount } from 'svelte';
  import LaunchNotice from './lib/launcher/LaunchNotice.svelte';
  import { wizardApi } from './lib/wizard';
  import TvShell from './shells/tv/TvShell.svelte';
  import Wizard from './shells/wizard/Wizard.svelte';

  // `unknown` : on attend la réponse du cœur. Si elle ne vient pas, le hub
  // démarre quand même sur MJTV (jamais bloqué par l'assistant).
  let wizard = $state<'unknown' | 'todo' | 'done'>('unknown');

  onMount(() => {
    wizardApi
      .done()
      .then((done) => (wizard = done ? 'done' : 'todo'))
      .catch(() => (wizard = 'done'));
  });
</script>

{#if wizard === 'todo'}
  <Wizard onfinished={() => (wizard = 'done')} />
{:else if wizard === 'done'}
  <TvShell />
{/if}
<LaunchNotice />
