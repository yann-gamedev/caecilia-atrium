import { createRawSnippet } from 'svelte';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';

import Dialog from './Dialog.svelte';
import Sheet from './Sheet.svelte';

const snippet = (html: string) => createRawSnippet(() => ({ render: () => html }));
const props = {
  open: true,
  title: 'Hapus transaksi?',
  onclose: () => {},
  children: snippet('<p>Isi</p>'),
  actions: snippet('<button>Batal</button>'),
};

describe.each([
  ['Dialog', Dialog],
  ['Sheet', Sheet],
])('%s', (_name, Modal) => {
  it('tidak merender apa pun saat tertutup', () => {
    expect(render(Modal, { props: { ...props, open: false } }).body).not.toContain('dialog');
  });

  it('adalah dialog modal yang dinamai oleh judulnya', () => {
    const { body } = render(Modal, { props });
    expect(body).toContain('role="dialog"');
    expect(body).toContain('aria-modal="true"');
    const labelId = /aria-labelledby="([^"]+)"/.exec(body)?.[1];
    expect(labelId).toBeTruthy();
    expect(body).toMatch(new RegExp(`<h2[^>]*id="${labelId}"[^>]*>Hapus transaksi\\?</h2>`));
  });

  it('menampilkan isi dan aksi', () => {
    const { body } = render(Modal, { props });
    expect(body).toContain('Isi');
    expect(body).toContain('Batal');
  });
});

it('Sheet punya tombol Tutup untuk pengguna mouse', () => {
  expect(render(Sheet, { props }).body).toContain('aria-label="Tutup"');
});
