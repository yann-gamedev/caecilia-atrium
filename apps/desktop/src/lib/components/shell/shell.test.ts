import { render } from 'svelte/server';
import { describe, expect, it } from 'vitest';

import type { AppStatus } from '../../types/app';
import Sidebar from './Sidebar.svelte';
import TopBar from './TopBar.svelte';

const links = (html: string) =>
  [...html.matchAll(/<a\b([^>]*)>([\s\S]*?)<\/a>/g)].map(([, attributes = '', content = '']) => ({
    href: /href="([^"]*)"/.exec(attributes)?.[1],
    current: /aria-current="([^"]*)"/.exec(attributes)?.[1],
    text: content.replace(/<svg[\s\S]*?<\/svg>|<[^>]*>|<!--[\s\S]*?-->/g, '').trim(),
  }));

describe('Sidebar', () => {
  const sidebar = (pathname: string) => links(render(Sidebar, { props: { pathname } }).body);

  it('menampilkan menu Phase 1 berurutan dengan Pengaturan terakhir', () => {
    expect(sidebar('/').map(({ href, text }) => [href, text])).toEqual([
      ['/', 'Beranda'],
      ['/finance', 'Keuangan'],
      ['/tasks', 'Tugas'],
      ['/accounts', 'Akun'],
      ['/settings', 'Pengaturan'],
    ]);
  });

  it.each([
    ['/', ['/']],
    ['/finance', ['/finance']],
    ['/finance/laporan', ['/finance']],
    ['/settings', ['/settings']],
    ['/financex', []],
  ])('pada %s menandai %j sebagai halaman aktif', (pathname, active) => {
    const current = sidebar(pathname).filter((link) => link.current === 'page');
    expect(current.map((link) => link.href)).toEqual(active);
  });
});

describe('TopBar', () => {
  const label = (status: AppStatus) =>
    /role="img"[^>]*aria-label="([^"]*)"/.exec(render(TopBar, { props: { status } }).body)?.[1];
  const module = (state: AppStatus['modules'][number]['state'], enabled = true) => ({
    key: 'developer' as const,
    enabled,
    state,
    lastSyncAt: null,
  });

  it.each<[string, AppStatus]>([
    ['Semua berjalan normal', { db: 'ok', modules: [] }],
    ['Semua berjalan normal', { db: 'ok', modules: [module('ok'), module('error', false)] }],
    ['Ada modul yang perlu diperiksa', { db: 'ok', modules: [module('needsAuth')] }],
    ['Ada modul yang perlu diperiksa', { db: 'ok', modules: [module('offline')] }],
    ['Ada yang bermasalah', { db: 'ok', modules: [module('offline'), module('error')] }],
    ['Ada yang bermasalah', { db: 'locked', modules: [] }],
  ])('menulis status "%s"', (expected, status) => {
    expect(label(status)).toBe(expected);
  });

  it('menonaktifkan pencarian yang belum berfungsi', () => {
    const { body } = render(TopBar, { props: { status: { db: 'ok', modules: [] } } });
    expect(body).toMatch(/<input[^>]*type="search"[^>]*>/);
    expect(/<input[^>]*>/.exec(body)?.[0]).toMatch(/\sdisabled/);
    expect(body).toContain('placeholder="Cari… Ctrl+K"');
  });
});
