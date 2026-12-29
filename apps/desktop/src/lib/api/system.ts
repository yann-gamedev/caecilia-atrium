import { call } from './client';

/** Mendaftarkan aplikasi ke Windows sekaligus menyimpan pengaturan `autostart`. */
export function setAutostart(enabled: boolean): Promise<{ enabled: boolean }> {
  return call<{ enabled: boolean }>('system_set_autostart', { enabled });
}
