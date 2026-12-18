/** Message affiché quand une app ne peut pas s'ouvrir (Chromium absent, adresse refusée…). */

export type LaunchErrorCode = 'chromium-missing' | 'invalid-url' | 'launch-failed';

let current = $state<LaunchErrorCode | null>(null);

export function launchNotice(): LaunchErrorCode | null {
  return current;
}

export function showLaunchNotice(code: LaunchErrorCode): void {
  current = code;
}

export function dismissLaunchNotice(): void {
  current = null;
}
