import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';

export default defineConfig({
  plugins: [
    sveltekit({
      // SPA statis untuk dibungkus Tauri (ADR-003). Tidak ada server Node.
      // SvelteKit 3 tidak lagi membaca svelte.config.js; konfigurasi ada di sini.
      adapter: adapter({ fallback: 'index.html' }),
    }),
  ],
});
