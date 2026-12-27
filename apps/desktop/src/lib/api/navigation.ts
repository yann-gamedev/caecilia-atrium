import { listen, type UnlistenFn } from '@tauri-apps/api/event';

/** Permintaan pindah halaman dari backend, misalnya menu tray Pengaturan. */
export function onNavigate(navigate: (path: string) => void): Promise<UnlistenFn> {
  return listen<{ path: string }>('app://navigate', ({ payload }) => navigate(payload.path));
}
