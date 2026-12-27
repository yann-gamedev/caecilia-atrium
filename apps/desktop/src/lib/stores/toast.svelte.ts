export type ToastTone = 'success' | 'error';
export type ToastItem = { id: number; tone: ToastTone; message: string };

const maxVisible = 3;
const durationMs = 4000;

class ToastStore {
  items = $state<ToastItem[]>([]);
  #nextId = 0;

  success(message: string) {
    this.#show('success', message);
  }

  error(message: string) {
    this.#show('error', message);
  }

  #show(tone: ToastTone, message: string) {
    const id = this.#nextId++;
    this.items = [...this.items, { id, tone, message }].slice(-maxVisible);
    // Aman untuk toast yang sudah terbuang: id-nya tidak pernah dipakai ulang.
    setTimeout(() => {
      this.items = this.items.filter((item) => item.id !== id);
    }, durationMs);
  }
}

/** Notifikasi singkat di pojok kanan bawah, ditampilkan oleh `ToastHost`. */
export const toast = new ToastStore();
