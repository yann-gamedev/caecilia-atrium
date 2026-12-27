import { beforeEach, describe, expect, it, vi } from 'vitest';
import { invoke } from '@tauri-apps/api/core';

import { getSettings, updateSettings } from './settings';

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
}));

const invokeMock = vi.mocked(invoke);

describe('settings', () => {
  beforeEach(() => {
    invokeMock.mockReset();
  });

  it('memanggil settings_get tanpa argumen', async () => {
    invokeMock.mockResolvedValueOnce({ theme: 'system' });
    await expect(getSettings()).resolves.toEqual({ theme: 'system' });
    expect(invokeMock).toHaveBeenCalledWith('settings_get');
  });

  it('mengirim hanya perubahan sebagai input settings_update', async () => {
    invokeMock.mockResolvedValueOnce({ theme: 'dark' });
    await expect(updateSettings({ theme: 'dark' })).resolves.toEqual({ theme: 'dark' });
    expect(invokeMock).toHaveBeenCalledWith('settings_update', { input: { theme: 'dark' } });
  });
});
