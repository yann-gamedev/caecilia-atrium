import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import { toast } from './toast.svelte';

const messages = () => toast.items.map((item) => item.message);

describe('toast', () => {
  beforeEach(() => {
    vi.useFakeTimers();
  });

  afterEach(() => {
    vi.runAllTimers();
    vi.useRealTimers();
  });

  it('menyimpan tone dan pesan', () => {
    toast.success('Transaksi disimpan');
    toast.error('Gagal menyimpan');
    expect(toast.items).toMatchObject([
      { tone: 'success', message: 'Transaksi disimpan' },
      { tone: 'error', message: 'Gagal menyimpan' },
    ]);
  });

  it('hilang sendiri setelah 4 detik', () => {
    toast.success('Pertama');
    vi.advanceTimersByTime(2000);
    toast.success('Kedua');
    vi.advanceTimersByTime(1999);
    expect(messages()).toEqual(['Pertama', 'Kedua']);
    vi.advanceTimersByTime(1);
    expect(messages()).toEqual(['Kedua']);
    vi.advanceTimersByTime(2000);
    expect(messages()).toEqual([]);
  });

  it('menampilkan maksimal 3 dan membuang yang terlama', () => {
    for (const message of ['1', '2', '3', '4']) toast.success(message);
    expect(messages()).toEqual(['2', '3', '4']);
  });

  it('memberi id berbeda untuk pesan yang sama', () => {
    toast.success('Sama');
    toast.success('Sama');
    expect(new Set(toast.items.map((item) => item.id)).size).toBe(2);
  });
});
