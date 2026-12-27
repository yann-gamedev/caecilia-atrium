import { createRawSnippet, type Component, type ComponentProps } from 'svelte';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';

import Badge from './Badge.svelte';
import Button from './Button.svelte';
import Card from './Card.svelte';

const text = (value: string) => createRawSnippet(() => ({ render: () => `<span>${value}</span>` }));

function html<Props extends Record<string, unknown>>(component: Component<Props>, props: Props) {
  return render(component as Component<Record<string, unknown>>, { props }).body;
}

const button = (props: Partial<ComponentProps<typeof Button>>) =>
  html(Button, { children: text('Simpan'), ...props });

describe('Button', () => {
  it('tidak mengirim form kecuali diminta', () => {
    expect(button({})).toContain('type="button"');
    expect(button({ type: 'submit' })).toContain('type="submit"');
  });

  it('menandai loading tanpa melepas fokus atau labelnya', () => {
    const loading = button({ loading: true });
    expect(loading).toContain('aria-busy="true"');
    expect(loading).toContain('aria-disabled="true"');
    expect(loading).not.toMatch(/\sdisabled/);
    expect(loading).toContain('Simpan');
    expect(button({})).not.toContain('aria-busy');
  });

  it('meneruskan disabled dan atribut native', () => {
    const disabled = button({ disabled: true, 'aria-label': 'Simpan data' });
    expect(disabled).toMatch(/\sdisabled/);
    expect(disabled).toContain('aria-label="Simpan data"');
  });
});

describe('Card', () => {
  it('menghubungkan judul dengan section dan menampilkan aksi', () => {
    const card = html(Card, { title: 'Akun', action: text('Lihat semua'), children: text('Isi') });
    const id = /aria-labelledby="([^"]+)"/.exec(card)?.[1];
    expect(id).toBeTruthy();
    expect(card).toMatch(new RegExp(`<h2[^>]*id="${id}"[^>]*>Akun</h2>`));
    expect(card).toContain('Lihat semua');
  });

  it('tidak membuat header tanpa judul atau aksi', () => {
    const card = html(Card, { children: text('Isi') });
    expect(card).not.toContain('<header');
    expect(card).not.toContain('aria-labelledby');
  });
});

describe('Badge', () => {
  it('memakai tone neutral secara default', () => {
    expect(html(Badge, { children: text('Aktif') })).toContain('neutral');
    expect(html(Badge, { tone: 'warning', children: text('Lewat') })).toContain('warning');
  });
});

it('komponen tidak memuat hex warna', () => {
  const sources = import.meta.glob<string>('../**/*.svelte', {
    query: '?raw',
    import: 'default',
    eager: true,
  });
  expect(Object.keys(sources).length).toBeGreaterThan(3);
  for (const [file, source] of Object.entries(sources)) {
    expect(source, file).not.toMatch(/#[\da-f]{3,8}\b/i);
  }
});
