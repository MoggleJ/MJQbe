/**
 * PS4 en lecture seule : types de `GET /api/v1/devices` (mjq-core::devices) et
 * conversion vers la zone « Connecté » du menu (lib/menu/status.ts).
 */
import type { StatusItem } from '../menu/status';

export type Ps4Power = 'on' | 'standby';
export type UpdateState = 'up_to_date' | 'update_available' | 'unknown';
export type Level = 'ok' | 'warn' | 'crit';

export interface Ps4Status {
  host_id: string;
  host_name: string;
  power: Ps4Power;
  running_app: { title_id: string; name: string } | null;
  system_version: string | null;
  latest_version: string;
  latest_source: 'embedded' | 'admin';
  update: UpdateState;
  level: Level;
  /** Secondes Unix. */
  checked_at: number;
}

export interface Devices {
  ps4: Ps4Status[];
}

export type Fetcher = (input: string) => Promise<{ ok: boolean; status: number; json(): Promise<unknown> }>;

export const API_BASE = 'http://127.0.0.1:8080';

export async function fetchDevices(fetcher: Fetcher = fetch, base = API_BASE): Promise<Devices> {
  const response = await fetcher(`${base}/api/v1/devices`);
  if (!response.ok) throw new Error(`HTTP ${response.status}`);
  return (await response.json()) as Devices;
}

/**
 * Ligne PS4 de la zone « Connecté ». Sans PS4 : `unconfigured`, donc masquée.
 * Orange si une mise à jour système est disponible, vert sinon.
 */
export function toStatusItem(devices: Devices, detail?: string): StatusItem {
  const ps4 = devices.ps4[0];
  if (!ps4) return { id: 'ps4', state: 'unconfigured' };
  const state = ps4.level === 'crit' ? 'error' : ps4.level === 'warn' ? 'warning' : 'ok';
  return { id: 'ps4', state, detail };
}

/** `now` et `checked_at` en secondes : « il y a N min » exprimé en minutes entières. */
export function minutesAgo(checkedAt: number, now: number): number {
  return Math.max(0, Math.floor((now - checkedAt) / 60));
}
