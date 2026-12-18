/** Types et fonctions pures de la supervision (testées par Vitest). */

export type Level = 'ok' | 'warn' | 'crit';
export type ServiceState = 'active' | 'inactive' | 'failed' | 'unknown';

/** Réponse de `GET /api/v1/features/supervision/health` (mjq-core::features::supervision). */
export interface Health {
  level: Level;
  memory: { total_kib: number; used_kib: number; used_percent: number; level: Level };
  cpu: { value: number; level: Level };
  temperature: { value: number; level: Level } | null;
  disk: { total_kib: number; used_kib: number; used_percent: number; level: Level } | null;
  services: { name: string; state: ServiceState; level: Level }[];
}

/** Adresse de l'API locale (docs/02-architecture.md : 127.0.0.1:8080). */
export const API_BASE = 'http://127.0.0.1:8080';
/** Rafraîchissement léger : un relevé toutes les 5 s, seulement page visible. */
export const REFRESH_MS = 5000;

export type Fetcher = (input: string) => Promise<{ ok: boolean; status: number; json(): Promise<unknown> }>;

export async function fetchHealth(fetcher: Fetcher = fetch, base = API_BASE): Promise<Health> {
  const response = await fetcher(`${base}/api/v1/features/supervision/health`);
  if (!response.ok) throw new Error(`HTTP ${response.status}`);
  return (await response.json()) as Health;
}

/** Kio vers « 1,5 Gio » (en français, séparateur selon la langue). */
export function formatKib(kib: number, locale = 'fr'): string {
  const units = ['Kio', 'Mio', 'Gio', 'Tio'];
  let value = kib;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit++;
  }
  const digits = value >= 100 || unit === 0 ? 0 : 1;
  return `${value.toLocaleString(locale, { maximumFractionDigits: digits, minimumFractionDigits: digits })} ${units[unit]}`;
}

export function formatPercent(value: number, locale = 'fr'): string {
  return `${value.toLocaleString(locale, { maximumFractionDigits: 0 })} %`;
}

export function formatTemperature(celsius: number, locale = 'fr'): string {
  return `${celsius.toLocaleString(locale, { maximumFractionDigits: 0 })} °C`;
}
