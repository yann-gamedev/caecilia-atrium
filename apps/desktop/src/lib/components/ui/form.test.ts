import type { Component } from 'svelte';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';

import Checkbox from './Checkbox.svelte';
import Input from './Input.svelte';
import SegmentedControl from './SegmentedControl.svelte';
import Select from './Select.svelte';
import Textarea from './Textarea.svelte';
import Toggle from './Toggle.svelte';

const options = [
  { value: 'expense', label: 'Pengeluaran' },
  { value: 'income', label: 'Pemasukan' },
];

const fields = { Input, Textarea, Select, Toggle, Checkbox } as unknown as Record<
  string,
  Component<Record<string, unknown>>
>;

function field(name: string, props: Record<string, unknown> = {}) {
  const component = fields[name];
  if (!component) throw new Error(`Komponen ${name} tidak ada`);
  return render(component, { props: { label: 'Catatan', options, ...props } }).body;
}

/** Tag kontrol native di dalam komponen. */
const control = (html: string) => /<(input|textarea|select)\b[^>]*>/.exec(html)?.[0] ?? '';
const attribute = (tag: string, name: string) => new RegExp(`\\s${name}="([^"]*)"`).exec(tag)?.[1];

describe.each(Object.keys(fields))('%s', (name) => {
  it('menghubungkan label dengan kontrol', () => {
    const html = field(name);
    const id = attribute(control(html), 'id');
    expect(id).toBeTruthy();
    expect(html).toMatch(new RegExp(`<label[^>]*for="${id}"[^>]*>[^<]*Catatan`));
  });

  it('menghubungkan pesan error dan menggantikan helper', () => {
    const html = field(name, { helper: 'Opsional', error: 'Wajib diisi' });
    const tag = control(html);
    expect(attribute(tag, 'aria-invalid')).toBe('true');
    const describedBy = attribute(tag, 'aria-describedby');
    expect(html).toMatch(new RegExp(`id="${describedBy}"[^>]*>Wajib diisi`));
    expect(html).not.toContain('Opsional');
  });

  it('menghubungkan helper tanpa menandai kontrol tidak valid', () => {
    const html = field(name, { helper: 'Opsional' });
    const tag = control(html);
    expect(attribute(tag, 'aria-invalid')).toBeUndefined();
    const describedBy = attribute(tag, 'aria-describedby');
    expect(html).toMatch(new RegExp(`id="${describedBy}"[^>]*>Opsional`));
    expect(attribute(control(field(name)), 'aria-describedby')).toBeUndefined();
  });

  it('meneruskan disabled', () => {
    expect(control(field(name, { disabled: true }))).toMatch(/\sdisabled/);
    expect(control(field(name))).not.toMatch(/\sdisabled/);
  });
});

it('Toggle diumumkan sebagai switch', () => {
  expect(attribute(control(field('Toggle')), 'role')).toBe('switch');
});

it('Select menampilkan placeholder yang tidak bisa dipilih', () => {
  const html = field('Select', { value: '', placeholder: 'Pilih kategori' });
  expect(html).toMatch(/<option[^>]*value=""[^>]*disabled[^>]*>Pilih kategori/);
});

describe('SegmentedControl', () => {
  const segmented = (props: Record<string, unknown> = {}) =>
    render(SegmentedControl as unknown as Component<Record<string, unknown>>, {
      props: { label: 'Tipe', options, value: 'income', ...props },
    }).body;

  it('membentuk satu radiogroup bernama dengan nilai terpilih', () => {
    const html = segmented();
    expect(html).toMatch(/role="radiogroup"[^>]*aria-label="Tipe"/);
    const radios = html.match(/<input[^>]*type="radio"[^>]*>/g) ?? [];
    expect(radios).toHaveLength(2);
    expect(new Set(radios.map((radio) => attribute(radio, 'name'))).size).toBe(1);
    expect(radios.filter((radio) => /\schecked/.test(radio))).toHaveLength(1);
    expect(radios[1]).toMatch(/\schecked/);
  });

  it('menampilkan error dan menonaktifkan semua pilihan', () => {
    const html = segmented({ disabled: true, error: 'Pilih tipe' });
    expect(html.match(/<input[^>]*\sdisabled/g)).toHaveLength(2);
    const describedBy = /aria-describedby="([^"]+)"/.exec(html)?.[1];
    expect(html).toMatch(new RegExp(`id="${describedBy}"[^>]*>Pilih tipe`));
  });
});
