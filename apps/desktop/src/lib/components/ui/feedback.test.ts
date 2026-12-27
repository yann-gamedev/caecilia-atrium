import Inbox from '@lucide/svelte/icons/inbox';
import { createRawSnippet } from 'svelte';
import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';

import type { AppErrorDTO } from '../../types/error';
import EmptyState from './EmptyState.svelte';
import ErrorState from './ErrorState.svelte';
import Skeleton from './Skeleton.svelte';
import Toast from './Toast.svelte';
import ToastHost from './ToastHost.svelte';

const error: AppErrorDTO = {
  code: 'DB_LOCKED',
  message: 'Basis data sedang terkunci. Coba lagi.',
  requestId: 'req-1',
  retryable: true,
};
const onretry = () => {};

it('EmptyState menampilkan ikon dekoratif, judul, kalimat, dan aksi', () => {
  const action = createRawSnippet(() => ({ render: () => '<button>Catat Transaksi</button>' }));
  const { body } = render(EmptyState, {
    props: { icon: Inbox, title: 'Belum ada transaksi', description: 'Catat dulu.', action },
  });
  expect(body).toMatch(/<svg[^>]*aria-hidden="true"/);
  expect(body).toContain('width="32"');
  expect(body).toContain('Belum ada transaksi');
  expect(body).toContain('Catat dulu.');
  expect(body).toContain('Catat Transaksi');
});

describe('ErrorState', () => {
  it('mengumumkan pesan galat', () => {
    const { body } = render(ErrorState, { props: { error, onretry } });
    expect(body).toContain('role="alert"');
    expect(body).toContain(error.message);
  });

  it('menampilkan Coba lagi hanya jika galat retryable dan ada aksinya', () => {
    const hasButton = (props: { error: AppErrorDTO; onretry?: () => void }) =>
      render(ErrorState, { props }).body.includes('<button');
    expect(hasButton({ error, onretry })).toBe(true);
    expect(hasButton({ error: { ...error, retryable: false }, onretry })).toBe(false);
    expect(hasButton({ error })).toBe(false);
  });

  it('menandai tombol saat sedang mencoba ulang', () => {
    const { body } = render(ErrorState, { props: { error, onretry, retrying: true } });
    expect(body).toContain('aria-busy="true"');
  });
});

it('Skeleton disembunyikan dari pembaca layar', () => {
  expect(render(Skeleton).body).toContain('aria-hidden="true"');
});

it('Toast menulis jenisnya sebagai teks, bukan hanya warna', () => {
  const { body } = render(Toast, { props: { tone: 'error', message: 'Koneksi terputus' } });
  expect(body).toContain('Gagal:');
  expect(body).toContain('Koneksi terputus');
});

it('ToastHost menyediakan live region sebelum ada toast', () => {
  expect(render(ToastHost).body).toContain('aria-live="polite"');
});
