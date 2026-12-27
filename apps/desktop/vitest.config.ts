import { defineConfig, mergeConfig } from 'vitest/config';
import viteConfig from './vite.config';

export default mergeConfig(
  viteConfig,
  defineConfig({
    test: {
      include: ['src/**/*.test.ts'],
      environment: 'node',
      // Tanpa ini Vitest mengosongkan isi CSS, padahal test kontras membacanya.
      css: { include: /tokens\.css/ },
    },
  }),
);
