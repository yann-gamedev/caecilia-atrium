import { describe, expect, it } from 'vitest';

import { formatDateLong, formatDateShort, formatRelative } from './date';

describe('tanggal bisnis', () => {
  it('memformat tanggal pendek dan lengkap', () => {
    expect(formatDateShort('2026-12-07')).toBe('7 Des');
    expect(formatDateLong('2026-12-07')).toBe('Senin, 7 Desember 2026');
  });

  it.each(['', '2026-02-30', '2026-13-01', '2026-12-07T00:00:00Z'])('menolak "%s"', (date) => {
    expect(() => formatDateShort(date)).toThrow(RangeError);
    expect(() => formatDateLong(date)).toThrow(RangeError);
  });
});

describe('formatRelative', () => {
  const now = new Date('2026-12-27T12:00:00Z');

  it.each([
    ['2026-12-27T11:59:01Z', 'baru saja'],
    ['2026-12-27T11:59:00Z', '1 menit lalu'],
    ['2026-12-27T11:00:01Z', '59 menit lalu'],
    ['2026-12-27T10:00:00Z', '2 jam lalu'],
    ['2026-12-26T12:00:00Z', '1 hari lalu'],
    ['2026-12-20T12:00:01Z', '6 hari lalu'],
    ['2026-12-20T12:00:00Z', '20 Des'],
  ])('%s menjadi %s', (instant, expected) => {
    expect(formatRelative(instant, { now })).toBe(expected);
  });

  it('memakai tanggal Asia/Jakarta secara default setelah 7 hari', () => {
    const instant = '2026-12-06T18:00:00Z';
    expect(formatRelative(instant, { now })).toBe('7 Des');
    expect(formatRelative(instant, { now, timeZone: 'UTC' })).toBe('6 Des');
  });

  it('menoleransi selisih jam kecil dan menampilkan tanggal untuk masa depan', () => {
    expect(formatRelative('2026-12-27T12:00:30Z', { now })).toBe('baru saja');
    expect(formatRelative('2026-12-28T12:00:00Z', { now })).toBe('28 Des');
  });

  it('menolak instant yang tidak valid', () => {
    expect(() => formatRelative('kemarin', { now })).toThrow(RangeError);
  });
});
