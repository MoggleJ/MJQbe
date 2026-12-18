import { api } from '../api/client';
import type { Action, MockButton, RemoteStatus, SessionView } from './types';

export const remoteApi = {
  status: () => api<RemoteStatus>('/features/remote'),
  start: () => api<SessionView>('/features/remote/start', { method: 'POST' }),
  act: (action: Action) => api<SessionView>('/features/remote/action', { method: 'POST', body: { action } }),
  cancel: () => api<void>('/features/remote/cancel', { method: 'POST' }),
  simulate: (button: MockButton) => api<void>('/features/remote/simulate', { method: 'POST', body: { button } }),
};

/** Clavier du PC de dev → bouton de la télécommande simulée. */
export function mockButtonFor(key: string): MockButton | null {
  switch (key) {
    case 'ArrowUp':
      return 'up';
    case 'ArrowDown':
      return 'down';
    case 'ArrowLeft':
      return 'left';
    case 'ArrowRight':
      return 'right';
    case 'Enter':
      return 'ok';
    case 'Escape':
    case 'Backspace':
      return 'back';
    case 'Home':
      return 'home';
    case '+':
      return 'volume_up';
    case '-':
      return 'volume_down';
    case 'm':
      return 'mute';
    case ' ':
      return 'other';
    default:
      return null;
  }
}
