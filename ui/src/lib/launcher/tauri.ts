/**
 * Vrai lanceur d'apps (#9), branché sur les commandes Tauri `launch_app` et
 * `close_app` (src-tauri/src/launch.rs).
 *
 * Hors de Tauri (`npm run ui:dev` dans un navigateur), le repli ouvre le site
 * dans un nouvel onglet : on peut développer l'interface sans le shell.
 */
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { CatalogApp } from '../catalog/types';
import { setLauncher } from './index';
import { showLaunchNotice, type LaunchErrorCode } from './notice.svelte';

/** Événement émis par le shell quand l'app ouverte s'est fermée (touche Accueil). */
export const APP_CLOSED_EVENT = 'mjqbe://app-closed';

const CODES: LaunchErrorCode[] = ['chromium-missing', 'invalid-url', 'launch-failed'];

export function inTauri(): boolean {
  return typeof globalThis !== 'undefined' && '__TAURI_INTERNALS__' in globalThis;
}

/** Transforme l'erreur d'une commande en code connu (repli : `launch-failed`). */
export function errorCode(err: unknown): LaunchErrorCode {
  const code = (err as { code?: unknown } | null)?.code;
  return CODES.find((c) => c === code) ?? 'launch-failed';
}

export async function launchWithTauri(app: CatalogApp): Promise<void> {
  if (!inTauri()) {
    globalThis.open?.(app.url, '_blank', 'noopener');
    return;
  }
  try {
    await invoke('launch_app', { request: { kind: app.kind, url: app.url } });
  } catch (err) {
    showLaunchNotice(errorCode(err));
  }
}

/** Ferme l'app ouverte et ramène MJTV au premier plan. */
export async function closeApp(): Promise<void> {
  if (inTauri()) await invoke('close_app');
}

/** Être prévenu quand l'app s'est fermée (retour à MJTV). Renvoie le désabonnement. */
export async function onAppClosed(listener: () => void): Promise<() => void> {
  if (!inTauri()) return () => {};
  return listen(APP_CLOSED_EVENT, listener);
}

/** À appeler une fois au démarrage : branche le vrai lanceur. */
export function installTauriLauncher(): void {
  setLauncher(launchWithTauri);
}
