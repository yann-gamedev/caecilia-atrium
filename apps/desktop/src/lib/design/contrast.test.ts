import { describe, expect, it } from 'vitest';

import css from './tokens.css?raw';

type Tokens = Record<string, string>;

/** Token hex dari blok CSS milik satu tema. */
function themeTokens(theme: 'light' | 'dark'): Tokens {
  const block = css.split(`[data-theme='${theme}'] {`)[1]?.split('}')[0] ?? '';
  return Object.fromEntries(
    [...block.matchAll(/(--[\w-]+):\s*(#[\da-f]{6});/gi)].map(([, name, hex]) => [name, hex]),
  );
}

/** Luminans relatif WCAG 2.x. */
function luminance(hex: string): number {
  const [r = 0, g = 0, b = 0] = [1, 3, 5].map((start) => {
    const channel = parseInt(hex.slice(start, start + 2), 16) / 255;
    return channel <= 0.04045 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

function contrast(first: string, second: string): number {
  const a = luminance(first);
  const b = luminance(second);
  return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
}

const surfaces = ['--bg', '--surface', '--surface-raised'];
const pairs: [text: string, background: string, minimum: number][] = [
  ...surfaces.map((surface): [string, string, number] => ['--text', surface, 4.5]),
  ...surfaces.map((surface): [string, string, number] => ['--text-secondary', surface, 4.5]),
  // Hanya untuk placeholder dan sumbu chart.
  ...surfaces.map((surface): [string, string, number] => ['--text-tertiary', surface, 3]),
  ['--on-accent', '--accent-solid', 4.5],
  ['--on-accent', '--accent-solid-hover', 4.5],
  ['--negative', '--negative-tint', 4.5],
  // Item nav aktif: label dan ikon.
  ['--text', '--accent-tint', 4.5],
  ['--accent', '--accent-tint', 3],
  // Area input: teks, placeholder, dan pesan error di bawahnya.
  ['--text', '--surface-sunken', 4.5],
  ['--text-secondary', '--surface-sunken', 3],
  ['--negative', '--surface', 4.5],
  ['--negative', '--bg', 4.5],
];

it('menghitung rasio acuan WCAG', () => {
  expect(contrast('#000000', '#ffffff')).toBeCloseTo(21);
  expect(contrast('#767676', '#ffffff')).toBeCloseTo(4.54, 2);
});

describe.each(['light', 'dark'] as const)('kontras tema %s', (theme) => {
  const tokens = themeTokens(theme);

  it.each(pairs)('%s di atas %s minimal %d:1', (text, background, minimum) => {
    const [foreground, surface] = [tokens[text], tokens[background]];
    if (!foreground || !surface) throw new Error(`Token ${text} atau ${background} tidak ada`);
    expect(contrast(foreground, surface)).toBeGreaterThanOrEqual(minimum);
  });
});
