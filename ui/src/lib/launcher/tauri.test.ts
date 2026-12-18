import { beforeEach, describe, expect, it, vi } from 'vitest';
import type { CatalogApp } from '../catalog/types';

const invoke = vi.fn();
vi.mock('@tauri-apps/api/core', () => ({ invoke: (...a: unknown[]) => invoke(...a) }));
vi.mock('@tauri-apps/api/event', () => ({ listen: vi.fn() }));

import { errorCode, launchWithTauri } from './tauri';
import { dismissLaunchNotice, launchNotice } from './notice.svelte';

const app = {
  id: 'netflix',
  name: 'Netflix',
  kind: 'web-drm',
  url: 'https://www.netflix.com',
  category: null,
  logo: { kind: 'text', text: 'N', bg: '#000', fg: '#fff' },
} satisfies CatalogApp;

beforeEach(() => {
  invoke.mockReset();
  dismissLaunchNotice();
  vi.unstubAllGlobals();
});

describe('errorCode', () => {
  it('garde les codes connus et replie le reste', () => {
    expect(errorCode({ code: 'chromium-missing' })).toBe('chromium-missing');
    expect(errorCode({ code: 'nope' })).toBe('launch-failed');
    expect(errorCode('texte')).toBe('launch-failed');
    expect(errorCode(null)).toBe('launch-failed');
  });
});

describe('launchWithTauri', () => {
  it('hors Tauri : ouvre un onglet sans passer par le shell', async () => {
    const open = vi.fn();
    vi.stubGlobal('open', open);
    await launchWithTauri(app);
    expect(open).toHaveBeenCalledWith(app.url, '_blank', 'noopener');
    expect(invoke).not.toHaveBeenCalled();
  });

  it('dans Tauri : envoie le type et l’adresse', async () => {
    vi.stubGlobal('__TAURI_INTERNALS__', {});
    invoke.mockResolvedValue({ mode: 'chromium', pid: 1 });
    await launchWithTauri(app);
    expect(invoke).toHaveBeenCalledWith('launch_app', {
      request: { kind: 'web-drm', url: 'https://www.netflix.com' },
    });
    expect(launchNotice()).toBeNull();
  });

  it('dans Tauri : Chromium absent affiche un message clair', async () => {
    vi.stubGlobal('__TAURI_INTERNALS__', {});
    invoke.mockRejectedValue({ code: 'chromium-missing', message: 'x' });
    await launchWithTauri(app);
    expect(launchNotice()).toBe('chromium-missing');
  });
});
