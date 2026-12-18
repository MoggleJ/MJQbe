import { api } from './api/client';

export interface NetworkInterface {
  name: string;
  kind: 'ethernet' | 'wifi';
  up: boolean;
}

export const wizardApi = {
  /** `true` si l'assistant est terminé. */
  done: () => api<{ done: boolean }>('/wizard').then((r) => r.done),
  setDone: (done: boolean) => api<{ done: boolean }>('/wizard', { method: 'POST', body: { done } }),
  network: () => api<NetworkInterface[]>('/network'),
};
