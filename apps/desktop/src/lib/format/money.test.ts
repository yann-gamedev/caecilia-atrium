import { describe, expect, it } from 'vitest';

import { formatMoney } from './money';

describe('formatMoney', () => {
  it.each([
    [1250000, 'IDR', 0, 'Rp 1.250.000'],
    [1250, 'USD', 2, 'US$12,50'],
    [5, 'USD', 2, 'US$0,05'],
    [100, 'EUR', 2, '€1,00'],
    [0, 'IDR', 0, 'Rp 0'],
  ])('memformat %d %s', (amount, currency, exponent, expected) => {
    expect(formatMoney(amount, currency, exponent)).toBe(expected);
  });

  it('tidak kehilangan presisi pada nominal besar', () => {
    expect(formatMoney(9007199254740991, 'IDR', 0)).toBe('Rp 9.007.199.254.740.991');
    expect(formatMoney(9007199254740991, 'USD', 2)).toBe('US$90.071.992.547.409,91');
    expect(formatMoney(9223372036854775807n, 'IDR', 0)).toBe('Rp 9.223.372.036.854.775.807');
  });

  it('menulis minus di depan simbol untuk nominal negatif', () => {
    expect(formatMoney(-15000, 'IDR', 0)).toBe('−Rp 15.000');
    expect(formatMoney(-5, 'USD', 2)).toBe('−US$0,05');
  });

  it('menulis tanda plus hanya jika signed', () => {
    expect(formatMoney(15000, 'IDR', 0, { signed: true })).toBe('+Rp 15.000');
    expect(formatMoney(-15000, 'IDR', 0, { signed: true })).toBe('−Rp 15.000');
    expect(formatMoney(0, 'IDR', 0, { signed: true })).toBe('Rp 0');
  });

  it('memakai tone sebagai arah uang untuk nominal yang disimpan positif', () => {
    expect(formatMoney(15000, 'IDR', 0, { signed: true, tone: 'negative' })).toBe('−Rp 15.000');
    expect(formatMoney(15000, 'IDR', 0, { signed: true, tone: 'positive' })).toBe('+Rp 15.000');
    expect(formatMoney(15000, 'IDR', 0, { signed: true, tone: 'neutral' })).toBe('Rp 15.000');
    expect(formatMoney(15000, 'IDR', 0, { tone: 'negative' })).toBe('Rp 15.000');
  });

  it('menolak nominal yang bukan integer', () => {
    expect(() => formatMoney(12.5, 'USD', 2)).toThrow(RangeError);
  });
});
