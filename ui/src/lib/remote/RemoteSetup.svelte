<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { t } from '../i18n/index.svelte';
  import { mockButtonFor, remoteApi } from './client';
  import type { Action, RemoteKey, RemoteStatus } from './types';

  /** `compact` : sans titre ni bouton « Annuler » (dans l'assistant). */
  let { compact = false, onsaved }: { compact?: boolean; onsaved?: () => void } = $props();

  const KEY_LABELS: Record<RemoteKey, string> = {
    up: 'remote.keys.up',
    down: 'remote.keys.down',
    left: 'remote.keys.left',
    right: 'remote.keys.right',
    ok: 'remote.keys.ok',
    back: 'remote.keys.back',
    home: 'remote.keys.home',
    volume_up: 'remote.keys.volume_up',
    volume_down: 'remote.keys.volume_down',
    mute: 'remote.keys.mute',
  };
  const ARROWS: Record<string, string> = { up: '▲', down: '▼', left: '◀', right: '▶' };

  let status = $state<RemoteStatus | null>(null);
  let error = $state<string | null>(null);
  let timer: ReturnType<typeof setInterval> | undefined;
  let saved = false;

  const session = $derived(status?.session ?? null);
  const active = $derived(session !== null && session.phase !== 'saved' && session.phase !== 'failed');

  async function refresh() {
    try {
      status = await remoteApi.status();
      error = null;
      if (status.session?.phase === 'saved' && !saved) {
        saved = true;
        onsaved?.();
      }
    } catch {
      error = 'remote.unreachable';
    }
  }

  async function start() {
    saved = false;
    try {
      await remoteApi.start();
      await refresh();
    } catch {
      error = 'remote.unreachable';
    }
  }

  async function act(action: Action) {
    try {
      await remoteApi.act(action);
    } catch {
      /* la session a pu se terminer entre-temps */
    }
    await refresh();
  }

  async function cancel() {
    await remoteApi.cancel().catch(() => undefined);
    await refresh();
  }

  /** Sans vrai récepteur, le clavier du PC joue la télécommande. */
  function onKeydown(event: KeyboardEvent) {
    if (!active || !status?.receiver.simulated) return;
    const button = mockButtonFor(event.key);
    if (!button) return;
    event.preventDefault();
    event.stopPropagation();
    remoteApi.simulate(button).catch(() => undefined);
  }

  onMount(() => {
    refresh();
    // L'état est relu tant qu'une page est ouverte : sans cela, le cœur annule le réglage.
    timer = setInterval(refresh, 400);
    window.addEventListener('keydown', onKeydown, true);
  });
  onDestroy(() => {
    if (timer) clearInterval(timer);
    if (typeof window !== 'undefined') window.removeEventListener('keydown', onKeydown, true);
    if (active) remoteApi.cancel().catch(() => undefined);
  });

  function noticeText(): string | null {
    const n = session?.notice;
    if (!n) return null;
    switch (n.kind) {
      case 'already_used':
        return t('remote.notice.already_used', { key: t(KEY_LABELS[n.key]) });
      case 'other_remote':
        return t('remote.notice.other_remote');
      case 'required':
        return t('remote.notice.required');
      case 'error':
        return t('remote.notice.error', { message: n.message });
    }
  }
</script>

<section class="setup" aria-live="polite">
  {#if !compact}
    <h1>{t('remote.title')}</h1>
  {/if}

  {#if error}
    <p class="warn">{t(error)}</p>
  {:else if status && !status.receiver.receiver}
    <p class="warn">{t('remote.no_receiver')}</p>
  {:else if !session}
    <!-- Pas de réglage en cours -->
    {#if status?.profile}
      <p>{t('remote.current_profile', { name: status.profile.name, keys: status.profile.keys })}</p>
    {:else}
      <p>{t('remote.no_profile')}</p>
    {/if}
    {#if status?.receiver.simulated}
      <p class="dim">{t('remote.simulated_hint')}</p>
    {/if}
    <div class="actions">
      <button data-focusable onclick={start}>
        {status?.profile ? t('remote.redo') : t('remote.start')}
      </button>
    </div>
  {:else if session.phase === 'listening'}
    <p class="big">{t('remote.listening')}</p>
    <p class="dim">{t('remote.listening_hint')}</p>
  {:else if session.phase === 'proposed' && session.brand}
    <p class="big">{t('remote.proposed', { brand: session.brand.name })}</p>
    <p class="dim">{t('remote.proposed_hint')}</p>
    <div class="actions">
      <button data-focusable onclick={() => act('accept')}>{t('remote.use_profile')}</button>
      <button data-focusable class="ghost" onclick={() => act('reject')}>{t('remote.learn_instead')}</button>
    </div>
  {:else if session.phase === 'learning' && session.current}
    <p class="dim">{t('remote.learning_progress', { done: session.learned.length, total: session.learned.length + session.remaining.length })}</p>
    <p class="big">
      {t('remote.press_key', { key: t(KEY_LABELS[session.current]) })}
      {#if ARROWS[session.current]}<span class="arrow" aria-hidden="true">{ARROWS[session.current]}</span>{/if}
    </p>
    {#if !session.current_required}
      <p class="dim">{t('remote.optional_hint')}</p>
    {/if}
    <div class="actions">
      {#if !session.current_required}
        <button data-focusable class="ghost" onclick={() => act('skip')}>{t('remote.skip')}</button>
      {/if}
      <button data-focusable class="ghost" onclick={() => act('restart')}>{t('remote.restart')}</button>
    </div>
  {:else if session.phase === 'review'}
    <p class="big">{t('remote.review')}</p>
    <p class="dim">{t('remote.review_hint')}</p>
    <div class="actions">
      <button data-focusable onclick={() => act('confirm')}>{t('remote.save')}</button>
      <button data-focusable class="ghost" onclick={() => act('restart')}>{t('remote.restart')}</button>
    </div>
  {:else if session.phase === 'complete'}
    <p class="big">{t('remote.saving')}</p>
  {:else if session.phase === 'saved'}
    <p class="big ok">{t('remote.saved')}</p>
    <div class="actions">
      <button data-focusable class="ghost" onclick={start}>{t('remote.redo')}</button>
    </div>
  {:else if session.phase === 'failed'}
    <p class="warn">{t('remote.failed')}</p>
    <div class="actions">
      <button data-focusable onclick={start}>{t('remote.retry')}</button>
    </div>
  {/if}

  {#if noticeText()}
    <p class="notice" role="status">{noticeText()}</p>
  {/if}

  {#if active && !compact}
    <div class="actions">
      <button data-focusable class="ghost" onclick={cancel}>{t('remote.cancel')}</button>
    </div>
  {/if}
</section>

<style>
  .setup {
    max-width: 44em;
  }
  h1 {
    margin: 0 0 0.8em;
    font-size: 2.2em;
  }
  .big {
    font-size: 1.6em;
    font-weight: 600;
    margin: 0.4em 0;
  }
  .arrow {
    margin-left: 0.4em;
    color: var(--accent);
  }
  .dim {
    color: var(--text-dim);
  }
  .warn {
    color: #ffb454;
  }
  .ok {
    color: #6fd08c;
  }
  .notice {
    margin-top: 1em;
    padding: 0.7em 1em;
    border-radius: var(--radius);
    background: var(--surface-hi);
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 0.8em;
    margin-top: 1.4em;
  }
  button {
    min-height: 44px;
    padding: 0.7em 1.4em;
    border: 0;
    border-radius: var(--radius);
    background: var(--accent);
    color: #fff;
    font: inherit;
    font-weight: 600;
    cursor: pointer;
  }
  button.ghost {
    background: var(--surface-hi);
    color: var(--text);
  }
  button:focus-visible {
    transform: scale(1.04);
  }
</style>
