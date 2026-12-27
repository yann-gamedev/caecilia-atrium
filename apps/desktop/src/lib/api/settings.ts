import type { SettingsDTO } from '../types/settings';
import { call } from './client';

export function getSettings(): Promise<SettingsDTO> {
  return call<SettingsDTO>('settings_get');
}

/** Kirim hanya pengaturan yang berubah; hasilnya adalah seluruh pengaturan terbaru. */
export function updateSettings(changes: Partial<SettingsDTO>): Promise<SettingsDTO> {
  return call<SettingsDTO>('settings_update', changes);
}
