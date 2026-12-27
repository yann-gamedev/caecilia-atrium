import { describe, expect, it } from 'vitest';

import { tabStops, wrapTarget } from './focus-trap';

const button = (id: string) => ({ id, type: 'button', name: '' });
const radio = (id: string, checked = false) => ({ id, type: 'radio', name: 'tipe', checked });

describe('tabStops', () => {
  it('menganggap satu grup radio sebagai satu perhentian, yaitu yang terpilih', () => {
    const [a, b, c, end] = [radio('a'), radio('b', true), radio('c'), button('end')];
    expect(tabStops([a, b, c, end])).toEqual([b, end]);
  });

  it('memakai radio pertama jika belum ada yang terpilih', () => {
    const [a, b] = [radio('a'), radio('b')];
    expect(tabStops([a, b])).toEqual([a]);
  });
});

describe('wrapTarget', () => {
  const [first, middle, last] = [button('1'), button('2'), button('3')];
  const stops = [first, middle, last];

  it('memutar fokus di kedua ujung', () => {
    expect(wrapTarget(stops, last, false)).toBe(first);
    expect(wrapTarget(stops, first, true)).toBe(last);
  });

  it('membiarkan browser memindahkan fokus di tengah', () => {
    expect(wrapTarget(stops, middle, false)).toBeNull();
    expect(wrapTarget(stops, middle, true)).toBeNull();
    expect(wrapTarget(stops, first, false)).toBeNull();
  });

  it('menarik kembali fokus yang berada di luar', () => {
    expect(wrapTarget(stops, null, false)).toBe(first);
    expect(wrapTarget(stops, button('luar'), true)).toBe(last);
  });

  it('mengenali radio mana pun di grup terakhir sebagai ujung', () => {
    const [a, b] = [radio('a'), radio('b')];
    expect(wrapTarget(tabStops([first, a, b]), b, false)).toBe(first);
  });
});
