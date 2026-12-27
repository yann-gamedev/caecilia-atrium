import { beforeEach, describe, expect, it, vi } from 'vitest';
import { invoke } from '@tauri-apps/api/core';

import { getStartupStatus, getStatus } from './app';

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
}));

const invokeMock = vi.mocked(invoke);

describe('app status', () => {
  beforeEach(() => {
    invokeMock.mockReset();
  });

  it('memanggil app_get_status tanpa argumen', async () => {
    invokeMock.mockResolvedValueOnce({ db: 'ok', modules: [] });
    await expect(getStatus()).resolves.toEqual({ db: 'ok', modules: [] });
    expect(invokeMock).toHaveBeenCalledWith('app_get_status');
  });

  it.each(['ok', 'locked', 'error'] as const)('meneruskan status DB %s', async (db) => {
    invokeMock.mockResolvedValueOnce({ db, modules: [] });
    await expect(getStartupStatus()).resolves.toEqual({ db, modules: [] });
  });

  it('menganggap galat IPC sebagai DB error', async () => {
    invokeMock.mockRejectedValueOnce(new Error('ipc mati'));
    await expect(getStartupStatus()).resolves.toEqual({ db: 'error', modules: [] });
  });
});
