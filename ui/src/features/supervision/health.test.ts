import { describe, expect, it } from 'vitest';
import { fetchHealth, formatKib, formatPercent, formatTemperature, type Health } from './health';

const sample: Health = {
  level: 'ok',
  memory: { total_kib: 2048, used_kib: 1024, used_percent: 50, level: 'ok' },
  cpu: { value: 12, level: 'ok' },
  temperature: null,
  disk: null,
  services: [],
};

describe('supervision', () => {
  it('formate les tailles', () => {
    expect(formatKib(512, 'en')).toBe('512 Kio');
    expect(formatKib(1536, 'en')).toBe('1.5 Mio');
    expect(formatKib(2 * 1024 * 1024, 'en')).toBe('2.0 Gio');
    expect(formatKib(264_212_084, 'en')).toBe('252 Gio');
  });

  it('formate la température', () => {
    expect(formatTemperature(48.4, 'en')).toBe('48 °C');
  });

  it('formate les pourcentages', () => {
    expect(formatPercent(49.6, 'en')).toBe('50 %');
  });

  it('lit la santé depuis l’API', async () => {
    let url = '';
    const result = await fetchHealth(async (u) => {
      url = u;
      return { ok: true, status: 200, json: async () => sample };
    }, 'http://x');
    expect(url).toBe('http://x/api/v1/features/supervision/health');
    expect(result).toEqual(sample);
  });

  it('signale une erreur HTTP', async () => {
    await expect(
      fetchHealth(async () => ({ ok: false, status: 503, json: async () => ({}) })),
    ).rejects.toThrow('HTTP 503');
  });
});
