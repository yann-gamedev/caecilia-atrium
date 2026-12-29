import { expect, it, vi } from 'vitest';
import { invoke } from '@tauri-apps/api/core';

import { setAutostart } from './system';

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
}));

it('mengirim pilihan autostart dan mengembalikan hasilnya', async () => {
  vi.mocked(invoke).mockResolvedValueOnce({ enabled: true });
  await expect(setAutostart(true)).resolves.toEqual({ enabled: true });
  expect(invoke).toHaveBeenCalledWith('system_set_autostart', { input: { enabled: true } });
});
