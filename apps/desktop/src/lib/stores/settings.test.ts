import { beforeEach, describe, expect, it, vi } from 'vitest';

import { ApiError } from '../api/client';
import { getSettings, updateSettings } from '../api/settings';
import { setAutostart } from '../api/system';
import type { AppErrorDTO } from '../types/error';
import type { SettingsDTO } from '../types/settings';
import { SettingsStore } from './settings.svelte';
import { theme } from './theme.svelte';
import { toast } from './toast.svelte';

vi.mock('../api/settings', () => ({ getSettings: vi.fn(), updateSettings: vi.fn() }));
vi.mock('../api/system', () => ({ setAutostart: vi.fn() }));
vi.mock('./theme.svelte', () => ({ theme: { set: vi.fn() } }));
vi.mock('./toast.svelte', () => ({ toast: { error: vi.fn() } }));

const saved: SettingsDTO = {
  theme: 'system',
  autostart: false,
  startMinimizedToTray: true,
  closeToTray: true,
  defaultCurrencyCode: 'IDR',
  timezone: 'Asia/Jakarta',
  weekStartsOn: 1,
  modules: {
    finance: true,
    tasks: true,
    calendar: false,
    accounts: true,
    developer: false,
    aiUsage: false,
    assistant: false,
    health: false,
  },
  notificationsShowContent: false,
};
const locked: AppErrorDTO = {
  code: 'DB_LOCKED',
  message: 'Basis data sedang terkunci. Coba lagi.',
  requestId: 'req-1',
  retryable: true,
};

async function loaded() {
  vi.mocked(getSettings).mockResolvedValueOnce(saved);
  const store = new SettingsStore();
  await store.load();
  return store;
}

beforeEach(() => vi.resetAllMocks());

describe('memuat pengaturan', () => {
  it('menyediakan nilai tersimpan', async () => {
    expect((await loaded()).current).toEqual(saved);
  });

  it('menyimpan galatnya, lalu menghapusnya saat berhasil diulang', async () => {
    const store = new SettingsStore();
    vi.mocked(getSettings).mockRejectedValueOnce(new ApiError(locked));
    await store.load();
    expect(store.error).toEqual(locked);
    vi.mocked(getSettings).mockResolvedValueOnce(saved);
    await store.load();
    expect(store.error).toBeNull();
    expect(store.current).toEqual(saved);
  });
});

describe('mengubah pengaturan', () => {
  it('langsung tampil dan hanya mengirim yang berubah', async () => {
    const store = await loaded();
    vi.mocked(updateSettings).mockResolvedValueOnce({ ...saved, weekStartsOn: 7 });
    const change = store.change('weekStartsOn', 7);
    expect(store.current?.weekStartsOn).toBe(7);
    await change;
    expect(updateSettings).toHaveBeenCalledWith({ weekStartsOn: 7 });
    expect(store.current?.weekStartsOn).toBe(7);
  });

  it('mengembalikan nilai dan menampilkan pesan jika gagal disimpan', async () => {
    const store = await loaded();
    vi.mocked(updateSettings).mockRejectedValueOnce(new ApiError(locked));
    await store.change('closeToTray', false);
    expect(store.current).toEqual(saved);
    expect(toast.error).toHaveBeenCalledWith(locked.message);
  });

  it('menerapkan tema seketika dan mengembalikannya jika gagal', async () => {
    const store = await loaded();
    vi.mocked(updateSettings).mockRejectedValueOnce(new ApiError(locked));
    const change = store.change('theme', 'dark');
    expect(theme.set).toHaveBeenLastCalledWith('dark');
    await change;
    expect(theme.set).toHaveBeenLastCalledWith('system');
  });

  it('mengubah autostart lewat pendaftaran Windows, bukan settings_update', async () => {
    const store = await loaded();
    vi.mocked(setAutostart).mockResolvedValueOnce({ enabled: true });
    await store.change('autostart', true);
    expect(setAutostart).toHaveBeenCalledWith(true);
    expect(updateSettings).not.toHaveBeenCalled();
    expect(store.current?.autostart).toBe(true);
  });

  it('mengirim perubahan beruntun satu per satu sesuai urutan', async () => {
    const store = await loaded();
    let finishFirst = () => {};
    vi.mocked(updateSettings)
      .mockImplementationOnce(
        () => new Promise((resolve) => (finishFirst = () => resolve({ ...saved, theme: 'dark' }))),
      )
      .mockRejectedValueOnce(new ApiError(locked));
    const first = store.change('theme', 'dark');
    const second = store.change('theme', 'light');
    await vi.waitFor(() => expect(updateSettings).toHaveBeenCalledTimes(1));
    finishFirst();
    await Promise.all([first, second]);
    // Yang kedua gagal, jadi kembali ke nilai terakhir yang benar-benar tersimpan.
    expect(store.current?.theme).toBe('dark');
  });

  it('tidak menimpa pilihan yang lebih baru saat yang lama gagal', async () => {
    const store = await loaded();
    vi.mocked(updateSettings)
      .mockRejectedValueOnce(new ApiError(locked))
      .mockResolvedValueOnce({ ...saved, theme: 'light' });
    await Promise.all([store.change('theme', 'dark'), store.change('theme', 'light')]);
    expect(store.current?.theme).toBe('light');
    expect(theme.set).toHaveBeenLastCalledWith('light');
  });

  it('menampilkan pilihan terakhir walaupun nilainya sama dengan yang gagal', async () => {
    const store = await loaded();
    vi.mocked(updateSettings)
      .mockRejectedValueOnce(new ApiError(locked))
      .mockResolvedValueOnce({ ...saved, theme: 'light' })
      .mockResolvedValueOnce({ ...saved, theme: 'dark' });
    await Promise.all([
      store.change('theme', 'dark'),
      store.change('theme', 'light'),
      store.change('theme', 'dark'),
    ]);
    expect(store.current?.theme).toBe('dark');
  });
});
