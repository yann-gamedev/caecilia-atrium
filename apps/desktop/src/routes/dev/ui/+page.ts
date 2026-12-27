import { error } from '@sveltejs/kit';

export const prerender = false;

export async function load() {
  // Konstanta build: di produksi impor ini dibuang, jadi galeri tidak ikut dibundel.
  if (import.meta.env.DEV) {
    return { Gallery: (await import('../../../lib/dev/UiGallery.svelte')).default };
  }
  error(404);
}
