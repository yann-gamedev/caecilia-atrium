import { ApiError } from '../api/client';
import { getSettings, updateSettings } from '../api/settings';
import { setAutostart } from '../api/system';
import { id } from '../i18n/id';
import type { AppErrorDTO } from '../types/error';
import type { SettingsDTO } from '../types/settings';
import { theme } from './theme.svelte';
import { toast } from './toast.svelte';

export class SettingsStore {
  /** Nilai yang tampil, termasuk perubahan yang masih disimpan. */
  current = $state.raw<SettingsDTO | null>(null);
  error = $state.raw<AppErrorDTO | null>(null);
  #saved: SettingsDTO | null = null;
  #queue: Promise<void> = Promise.resolve();
  /** Perubahan terbaru per key, supaya hasil yang lama tidak menimpanya. */
  #latest: Partial<Record<keyof SettingsDTO, symbol>> = {};

  async load() {
    try {
      this.#saved = await getSettings();
      this.current = this.#saved;
      this.error = null;
    } catch (error) {
      if (!(error instanceof ApiError)) throw error;
      this.error = error.dto;
    }
  }

  /** Tampilkan perubahan seketika, lalu simpan. Nilainya dikembalikan jika gagal disimpan. */
  change<K extends keyof SettingsDTO>(key: K, value: SettingsDTO[K]): Promise<void> {
    const change = Symbol(key);
    this.#latest[key] = change;
    this.#show(key, value);
    // Berurutan, supaya nilai yang tersimpan terakhir adalah pilihan terakhir.
    this.#queue = this.#queue.then(async () => {
      await this.#save(key, value);
      if (this.#saved && this.#latest[key] === change) this.#show(key, this.#saved[key]);
    });
    return this.#queue;
  }

  async #save<K extends keyof SettingsDTO>(key: K, value: SettingsDTO[K]) {
    if (!this.#saved) return;
    try {
      if (key === 'autostart') {
        const { enabled } = await setAutostart(value === true);
        this.#saved = { ...this.#saved, autostart: enabled };
      } else {
        this.#saved = await updateSettings({ [key]: value });
      }
    } catch (error) {
      toast.error(error instanceof ApiError ? error.dto.message : id.error.internal);
    }
  }

  #show<K extends keyof SettingsDTO>(key: K, value: SettingsDTO[K]) {
    if (!this.current || this.current[key] === value) return;
    this.current = { ...this.current, [key]: value };
    if (key === 'theme') theme.set(this.current.theme);
  }
}
