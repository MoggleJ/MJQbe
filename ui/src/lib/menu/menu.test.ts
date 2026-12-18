import { describe, expect, it } from 'vitest';
import { levelOf, overall, visibleStatus, type StatusItem } from './status';
import { nextTip, TIP_COUNT, tipKey } from './tips';

const items = (over: Partial<Record<StatusItem['id'], StatusItem['state']>>): StatusItem[] =>
  (['network', 'ir', 'majordome', 'server', 'ps4'] as const).map((id) => ({
    id,
    state: over[id] ?? 'unconfigured',
  }));

describe('statut Connecté', () => {
  it('masque les éléments optionnels non configurés', () => {
    const ids = visibleStatus(items({ network: 'ok', ir: 'ok' })).map((i) => i.id);
    expect(ids).toEqual(['network', 'ir']);
  });
  it('garde réseau et IR même non configurés, dans l’ordre fixe', () => {
    const ids = visibleStatus(items({ ps4: 'ok', majordome: 'error' })).map((i) => i.id);
    expect(ids).toEqual(['network', 'ir', 'majordome', 'ps4']);
  });
  it('vert / orange / rouge', () => {
    expect([levelOf('ok'), levelOf('warning'), levelOf('error')]).toEqual(['green', 'orange', 'red']);
  });
  it('état global = le pire des éléments visibles', () => {
    expect(overall(items({ network: 'ok', ir: 'ok' }))).toBe('ok');
    expect(overall(items({ network: 'ok', ir: 'ok', server: 'warning' }))).toBe('warning');
    expect(overall(items({ network: 'ok', ir: 'ok', majordome: 'error' }))).toBe('error');
  });
});

describe('astuces', () => {
  it('boucle sur les astuces', () => {
    expect(nextTip(0, 3)).toBe(1);
    expect(nextTip(2, 3)).toBe(0);
    expect(nextTip(TIP_COUNT - 1)).toBe(0);
  });
  it('valeur invalide → première astuce', () => {
    expect(nextTip(-1)).toBe(0);
    expect(nextTip(1.5)).toBe(0);
  });
  it('clé de traduction', () => expect(tipKey(2)).toBe('menu.tips.2'));
});
