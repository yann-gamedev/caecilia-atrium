import type { Theme } from '../types/settings';

class ThemeStore {
  preference = $state<Theme>('system');
  #system: MediaQueryList | undefined;

  /** Mengganti tema yang tampil. Menyimpannya ke pengaturan adalah tugas pemanggil. */
  set(preference: Theme) {
    this.preference = preference;
    this.#system ??= matchMedia('(prefers-color-scheme: dark)');
    this.#system.onchange = () => this.#apply();
    this.#apply();
  }

  #apply() {
    const system = this.#system?.matches ? 'dark' : 'light';
    document.documentElement.dataset.theme =
      this.preference === 'system' ? system : this.preference;
  }
}

/** Tema saat runtime. Tema pertama sudah dipasang shell sebelum halaman digambar. */
export const theme = new ThemeStore();
