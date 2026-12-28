import { afterEach, beforeEach, expect, it, vi } from 'vitest';

const media = { matches: false, onchange: null as (() => void) | null };
const root = { dataset: {} as Record<string, string> };

function changeSystemTheme(dark: boolean) {
  media.matches = dark;
  media.onchange?.();
}

async function loadTheme() {
  vi.resetModules();
  return (await import('./theme.svelte')).theme;
}

beforeEach(() => {
  media.matches = false;
  media.onchange = null;
  root.dataset = {};
  vi.stubGlobal('matchMedia', () => media);
  vi.stubGlobal('document', { documentElement: root });
});

afterEach(() => vi.unstubAllGlobals());

it('menerapkan tema yang dipilih, apa pun tema sistemnya', async () => {
  const theme = await loadTheme();
  theme.set('dark');
  expect(theme.preference).toBe('dark');
  expect(root.dataset.theme).toBe('dark');
  changeSystemTheme(true);
  theme.set('light');
  expect(root.dataset.theme).toBe('light');
});

it('mengikuti perubahan tema sistem selama pilihannya system', async () => {
  const theme = await loadTheme();
  theme.set('system');
  expect(root.dataset.theme).toBe('light');
  changeSystemTheme(true);
  expect(root.dataset.theme).toBe('dark');
  theme.set('light');
  changeSystemTheme(false);
  changeSystemTheme(true);
  expect(root.dataset.theme).toBe('light');
});
