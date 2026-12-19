<script lang="ts">
  import { setAppearance, appearance } from '../../lib/appearance/state.svelte';
  import { THEMES, THEME_SWATCH } from '../../lib/appearance/themes';
  import { LOCALES, locale, setLocale, t } from '../../lib/i18n/index.svelte';
  import { focusFirst, onRemote, startNavigation } from '../../lib/nav';
  import RemoteSetup from '../../lib/remote/RemoteSetup.svelte';
  import { wizardApi, type NetworkInterface } from '../../lib/wizard';
  import { STEPS, nextStep, prevStep, stepIndex, type MajordomeChoice, type Step } from './steps';

  let { onfinished }: { onfinished: () => void } = $props();

  let step = $state<Step>('language');
  let majordome = $state<MajordomeChoice>(null);
  let network = $state<NetworkInterface[] | null>(null);
  let saveError = $state(false);
  const a = appearance();

  const index = $derived(stepIndex(step));

  function go(to: Step) {
    step = to;
    majordome = null;
  }

  async function finish() {
    saveError = false;
    try {
      await wizardApi.setDone(true);
      onfinished();
    } catch {
      saveError = true;
    }
  }

  // Étape Réseau : lecture à l'arrivée seulement.
  $effect(() => {
    if (step === 'network' && network === null) {
      wizardApi
        .network()
        .then((list) => (network = list))
        .catch(() => (network = []));
    }
  });

  // Entrée dans une étape : focus sur le premier bouton utile.
  $effect(() => {
    void step;
    void majordome;
    queueMicrotask(() => focusFirst());
  });

  // Une seule écoute pour la télécommande. Retour = étape précédente.
  $effect(() => {
    const stop = startNavigation();
    const off = onRemote('back', () => {
      if (step === 'language') return false;
      go(prevStep(step));
    });
    return () => {
      off();
      stop();
    };
  });
</script>

<div class="wizard">
  <nav aria-label={t('wizard.steps')}>
    <div class="brand">
      <img src="/logo.svg" alt="" width="40" height="40" />
      <span>MJQbe</span>
    </div>
    <ol>
      {#each STEPS as s, i (s)}
        <li class:current={s === step} class:past={i < index} aria-current={s === step ? 'step' : undefined}>
          <span class="dot">{i < index ? '✓' : i + 1}</span>
          {t(`wizard.steps_names.${s}`)}
        </li>
      {/each}
    </ol>
  </nav>

  <main>
    <h1 data-testid="step-title">{t(`wizard.${step}.title`)}</h1>

    {#if step === 'language'}
      <p class="dim">{t('wizard.language.hint')}</p>
      <div class="row" role="radiogroup" aria-label={t('language.label')}>
        {#each LOCALES as code (code)}
          <button
            role="radio"
            aria-checked={locale() === code}
            data-focusable
            data-nav-autofocus={locale() === code ? '' : undefined}
            onclick={() => setLocale(code)}
          >
            {t(`language.${code}`)}
          </button>
        {/each}
      </div>
    {:else if step === 'network'}
      {#if network === null}
        <p class="dim">{t('wizard.network.loading')}</p>
      {:else if network.length === 0}
        <p>{t('wizard.network.none')}</p>
      {:else}
        <ul class="list">
          {#each network as nic (nic.name)}
            <li>
              <strong>{t(`wizard.network.kind.${nic.kind}`)}</strong>
              <span class="dim">{nic.name}</span>
              <span class:ok={nic.up} class:warn={!nic.up}>
                {nic.up ? t('wizard.network.up') : t('wizard.network.down')}
              </span>
            </li>
          {/each}
        </ul>
      {/if}
      <p class="dim">{t('wizard.network.hint')}</p>
    {:else if step === 'remote'}
      <RemoteSetup compact />
      <p class="dim">{t('wizard.remote.later')}</p>
    {:else if step === 'server'}
      <p>{t('wizard.server.text')}</p>
      <p class="dim">{t('wizard.server.later')}</p>
    {:else if step === 'majordome'}
      <p class="big">{t('wizard.majordome.question')}</p>
      {#if majordome === null}
        <div class="row">
          <button data-focusable onclick={() => (majordome = 'yes')}>{t('wizard.majordome.yes')}</button>
          <button data-focusable class="ghost" onclick={() => (majordome = 'no')}>{t('wizard.majordome.no')}</button>
        </div>
      {:else if majordome === 'yes'}
        <p>{t('wizard.majordome.pairing_soon')}</p>
      {:else}
        <p class="big">{t('wizard.majordome.other_question')}</p>
        <p class="dim">{t('wizard.majordome.other_v2')}</p>
      {/if}
    {:else if step === 'admin'}
      <p>{t('wizard.admin.text')}</p>
      <p class="dim">{t('wizard.admin.later')}</p>
    {:else if step === 'theme'}
      <p class="dim">{t('wizard.theme.hint')}</p>
      <div class="themes" role="radiogroup" aria-label={t('features.appearance.theme')}>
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
    {:else}
      <p class="big ok">{t('wizard.done.text')}</p>
      <p class="dim">{t('wizard.done.hint')}</p>
      {#if saveError}
        <p class="warn" role="alert">{t('wizard.done.error')}</p>
      {/if}
    {/if}

    <footer>
      {#if index > 0}
        <button data-focusable class="ghost" onclick={() => go(prevStep(step))}>{t('wizard.back')}</button>
      {/if}
      {#if step === 'done'}
        <button data-focusable onclick={finish}>{t('wizard.finish')}</button>
      {:else}
        <button data-focusable onclick={() => go(nextStep(step))}>
          {step === 'remote' || step === 'server' || step === 'admin' ? t('wizard.next_or_skip') : t('wizard.next')}
        </button>
      {/if}
    </footer>
  </main>
</div>

<style>
  .wizard {
    display: grid;
    grid-template-columns: 300px 1fr;
    height: 100%;
  }
  nav {
    padding: 1.2em;
    background: var(--surface);
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 0.6em;
    margin-bottom: 1.4em;
    font-size: 1.4em;
    font-weight: 700;
  }
  ol {
    margin: 0;
    padding: 0;
    list-style: none;
    display: grid;
    gap: 0.5em;
  }
  li {
    display: flex;
    align-items: center;
    gap: 0.7em;
    padding: 0.5em 0.7em;
    border-radius: var(--radius);
    color: var(--text-dim);
  }
  li.current {
    background: var(--surface-hi);
    color: var(--text);
    font-weight: 600;
  }
  .dot {
    display: inline-grid;
    place-items: center;
    width: 1.8em;
    height: 1.8em;
    border-radius: 50%;
    background: var(--surface-hi);
    font-size: 0.85em;
  }
  li.past .dot,
  li.current .dot {
    background: var(--accent);
    color: #fff;
  }
  main {
    display: flex;
    flex-direction: column;
    gap: 1em;
    padding: 3em 3.5em;
    overflow: auto;
  }
  h1 {
    margin: 0;
    font-size: 2.2em;
  }
  p {
    margin: 0;
  }
  .big {
    font-size: 1.5em;
    font-weight: 600;
  }
  .dim {
    color: var(--text-dim);
  }
  .ok {
    color: #6fd08c;
  }
  .warn {
    color: #ffb454;
  }
  .row {
    display: flex;
    flex-wrap: wrap;
    gap: 0.8em;
  }
  .list {
    margin: 0;
    padding: 0;
    list-style: none;
    display: grid;
    gap: 0.6em;
    max-width: 32em;
  }
  .list li {
    display: flex;
    gap: 1em;
    padding: 0.8em 1em;
    background: var(--surface);
    color: var(--text);
  }
  .list li span:last-child {
    margin-left: auto;
  }
  .themes {
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    gap: 0.8em;
    max-width: 48em;
  }
  .theme {
    flex-direction: column;
    padding: 0.6em;
  }
  .swatch {
    display: flex;
    gap: 0.3em;
    align-items: flex-end;
    width: 100%;
    height: 3em;
    padding: 0.4em;
    border-radius: 8px;
  }
  .swatch i {
    flex: 1;
    height: 100%;
    border-radius: 4px;
  }
  footer {
    display: flex;
    gap: 0.8em;
    margin-top: auto;
    padding-top: 1.5em;
  }
  button {
    min-height: 44px;
    padding: 0.7em 1.4em;
    border: 2px solid transparent;
    border-radius: var(--radius);
    background: var(--accent);
    color: #fff;
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  button.ghost,
  .row button,
  .theme {
    background: var(--surface-hi);
    color: var(--text);
  }
  button[aria-checked='true'] {
    border-color: var(--accent);
  }
  .row button.ghost {
    background: var(--surface-hi);
  }
  button:focus-visible {
    transform: scale(1.04);
  }
</style>
