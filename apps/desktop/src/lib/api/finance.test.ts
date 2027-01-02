import { beforeEach, describe, expect, it, vi } from 'vitest';
import { invoke } from '@tauri-apps/api/core';

import { listCurrencies } from './finance';

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
}));

const invokeMock = vi.mocked(invoke);

describe('finance', () => {
  beforeEach(() => {
    invokeMock.mockReset();
  });

  it('memanggil finance_list_currencies tanpa argumen', async () => {
    const idr = {
      currencyCode: 'IDR',
      minorUnitExponent: 0,
      displayName: 'Rupiah',
      isActive: true,
    };
    invokeMock.mockResolvedValueOnce([idr]);
    await expect(listCurrencies()).resolves.toEqual([idr]);
    expect(invokeMock).toHaveBeenCalledWith('finance_list_currencies');
  });
});
