import { describe, expect, it } from 'vitest';
import { fetchDevices, minutesAgo, toStatusItem, type Devices, type Ps4Status } from './ps4';

const base: Ps4Status = {
  host_id: 'A',
  host_name: 'PS4',
  power: 'standby',
  running_app: null,
  system_version: '13.02',
  latest_version: '14.04',
  latest_source: 'embedded',
  update: 'update_available',
  level: 'warn',
  checked_at: 1000,
};

describe('PS4', () => {
  it('masque la ligne sans PS4', () => {
    expect(toStatusItem({ ps4: [] })).toEqual({ id: 'ps4', state: 'unconfigured' });
  });

  it('orange si une mise à jour est disponible, vert sinon', () => {
    expect(toStatusItem({ ps4: [base] }, 'x').state).toBe('warning');
    expect(toStatusItem({ ps4: [{ ...base, level: 'ok', update: 'up_to_date' }] }).state).toBe('ok');
    expect(toStatusItem({ ps4: [{ ...base, level: 'crit' }] }).state).toBe('error');
  });

  it('lit /api/v1/devices', async () => {
    const devices: Devices = { ps4: [base] };
    let url = '';
    const result = await fetchDevices(async (u) => {
      url = u;
      return { ok: true, status: 200, json: async () => devices };
    }, 'http://x');
    expect(url).toBe('http://x/api/v1/devices');
    expect(result).toEqual(devices);
    await expect(fetchDevices(async () => ({ ok: false, status: 503, json: async () => ({}) }))).rejects.toThrow('HTTP 503');
  });

  it('calcule le délai depuis la dernière vérification', () => {
    expect(minutesAgo(1000, 1000 + 125)).toBe(2);
    expect(minutesAgo(1000, 900)).toBe(0);
  });
});
