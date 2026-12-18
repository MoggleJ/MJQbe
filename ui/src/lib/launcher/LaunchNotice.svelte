<script lang="ts">
  import { tick } from 'svelte';
  import { t } from '../i18n/index.svelte';
  import { focusFirst, onRemote } from '../nav';
  import { dismissLaunchNotice, launchNotice } from './notice.svelte';

  const code = $derived(launchNotice());
  let box = $state<HTMLElement>();

  $effect(() => {
    if (!code) return;
    // Retour et Accueil ferment le message avant tout autre gestionnaire.
    const off = [onRemote('back', dismiss), onRemote('home', dismiss), onRemote('ok', () => false)];
    tick().then(() => box && focusFirst(box));
    return () => off.forEach((f) => f());
  });

  function dismiss(): boolean {
    dismissLaunchNotice();
    return true;
  }
</script>

{#if code}
  <div class="overlay">
    <div class="box" role="alertdialog" aria-modal="true" aria-labelledby="launch-notice-title" data-nav-trap bind:this={box}>
      <h2 id="launch-notice-title">{t('launcher.error.title')}</h2>
      <p>{t(`launcher.error.${code}`)}</p>
      <button data-focusable data-nav-autofocus onclick={dismiss}>{t('launcher.error.close')}</button>
    </div>
  </div>
{/if}

<style>
  .overlay {
    position: fixed;
    inset: 0;
    display: grid;
    place-items: center;
    background: rgb(0 0 0 / 0.6);
    z-index: 100;
  }
  .box {
    max-width: 38rem;
    padding: 2rem 2.5rem;
    border-radius: 1rem;
    background: var(--surface, #1b2230);
    color: var(--text, #fff);
    display: grid;
    gap: 1rem;
  }
  h2,
  p {
    margin: 0;
  }
  button {
    justify-self: start;
    font: inherit;
    padding: 0.7rem 1.6rem;
    border-radius: 0.6rem;
    border: 2px solid transparent;
    background: var(--accent, #4f8cff);
    color: #fff;
    cursor: pointer;
  }
  button:focus-visible {
    outline: 3px solid #fff;
    outline-offset: 3px;
  }
</style>
