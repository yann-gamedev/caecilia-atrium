import { beforeEach, describe, expect, it, vi } from 'vitest';
import { invoke } from '@tauri-apps/api/core';

import { ApiError, call } from './client';
import { getInfo } from './app';
import type { AppErrorDTO } from '../types/error';

vi.mock('@tauri-apps/api/core', () => ({
  invoke: vi.fn(),
}));

const invokeMock = vi.mocked(invoke);

async function captureError(promise: Promise<unknown>): Promise<unknown> {
  try {
    await promise;
  } catch (err) {
    return err;
  }
  throw new Error('promise tidak di-reject');
}

function expectSafeInternal(err: unknown, leaked: string[]): AppErrorDTO {
  expect(err).toBeInstanceOf(ApiError);
  const apiErr = err as ApiError;
  const dto = apiErr.dto;
  expect(dto.code).toBe('INTERNAL');
  expect(typeof dto.message).toBe('string');
  expect(dto.message.length).toBeGreaterThan(0);
  expect(dto.requestId).toMatch(/\S/);
  expect(dto.retryable).toBe(false);
  for (const secret of leaked) {
    expect(dto.message).not.toContain(secret);
    expect(apiErr.message).not.toContain(secret);
  }
  return dto;
}

beforeEach(() => {
  invokeMock.mockReset();
});

describe('call', () => {
  it('tanpa argumen hanya mengirim nama command', async () => {
    invokeMock.mockResolvedValueOnce({ ok: 1 });

    const result = await call<{ ok: number }>('app_get_status');

    expect(result).toEqual({ ok: 1 });
    expect(invokeMock).toHaveBeenCalledTimes(1);
    expect(invokeMock.mock.calls[0]).toEqual(['app_get_status']);
  });

  it('dengan input membungkusnya sebagai { input }', async () => {
    invokeMock.mockResolvedValueOnce({ enabled: true });

    const result = await call('system_set_autostart', { enabled: true });

    expect(result).toEqual({ enabled: true });
    expect(invokeMock).toHaveBeenCalledWith('system_set_autostart', {
      input: { enabled: true },
    });
  });

  it('input false tetap dikirim', async () => {
    invokeMock.mockResolvedValueOnce(null);

    await call('settings_update', false);

    expect(invokeMock).toHaveBeenCalledWith('settings_update', { input: false });
  });

  it('input null tetap dikirim', async () => {
    invokeMock.mockResolvedValueOnce(null);

    await call('settings_update', null);

    expect(invokeMock).toHaveBeenCalledWith('settings_update', { input: null });
  });

  it('error AppErrorDTO valid diteruskan apa adanya dalam ApiError', async () => {
    const dto: AppErrorDTO = {
      code: 'VALIDATION_FAILED',
      message: 'Nominal wajib diisi',
      requestId: 'req-123',
      retryable: false,
      field: 'amountMinor',
    };
    invokeMock.mockRejectedValueOnce(dto);

    const err = await captureError(call('finance_create_transaction', {}));

    expect(err).toBeInstanceOf(ApiError);
    expect(err).toBeInstanceOf(Error);
    expect((err as ApiError).message).toBe(dto.message);
    expect((err as ApiError).dto).toEqual(dto);
  });

  it('error AppErrorDTO tanpa field opsional tetap valid', async () => {
    const dto: AppErrorDTO = {
      code: 'DB_LOCKED',
      message: 'Database sedang dipakai',
      requestId: 'req-456',
      retryable: true,
    };
    invokeMock.mockRejectedValueOnce(dto);

    const err = await captureError(call('app_get_status'));

    expect((err as ApiError).dto).toEqual(dto);
  });

  it('Error JS tak dikenal menjadi INTERNAL tanpa membocorkan pesan', async () => {
    invokeMock.mockRejectedValueOnce(new Error('rusqlite: no such table secret_tokens'));

    const err = await captureError(call('app_get_status'));

    expectSafeInternal(err, ['rusqlite', 'secret_tokens']);
  });

  it('string mentah menjadi INTERNAL tanpa membocorkan pesan', async () => {
    invokeMock.mockRejectedValueOnce('panic at C:\\Users\\x\\data.db token=abc');

    const err = await captureError(call('app_get_status'));

    expectSafeInternal(err, ['panic', 'token=abc', 'data.db']);
  });

  it.each([
    ['undefined', undefined],
    ['null', null],
    ['angka', 42],
    ['objek kosong', {}],
  ])('nilai reject %s menjadi INTERNAL', async (_label, value) => {
    invokeMock.mockRejectedValueOnce(value);

    const err = await captureError(call('app_get_status'));

    expectSafeInternal(err, []);
  });

  it.each([
    ['kode asing', { code: 'OTHER', message: 'bocor-6', requestId: 'r', retryable: false }],
    [
      'field salah',
      { code: 'VALIDATION_FAILED', message: 'bocor-7', requestId: 'r', retryable: false, field: 3 },
    ],
    ['requestId salah', { code: 'NOT_FOUND', message: 'bocor-8', requestId: 1, retryable: false }],
    ['tanpa message', { code: 'NOT_FOUND', requestId: 'r', retryable: false }],
    ['tanpa requestId', { code: 'NOT_FOUND', message: 'bocor-1', retryable: false }],
    ['tanpa retryable', { code: 'NOT_FOUND', message: 'bocor-2', requestId: 'r' }],
    ['code bukan string', { code: 7, message: 'bocor-3', requestId: 'r', retryable: false }],
    [
      'retryable bukan boolean',
      { code: 'NOT_FOUND', message: 'bocor-4', requestId: 'r', retryable: 'yes' },
    ],
    [
      'message bukan string',
      { code: 'NOT_FOUND', message: { raw: 'bocor-5' }, requestId: 'r', retryable: false },
    ],
  ])('DTO rusak (%s) menjadi INTERNAL yang aman', async (_label, value) => {
    invokeMock.mockRejectedValueOnce(value);

    const err = await captureError(call('app_get_status'));

    expectSafeInternal(err, ['bocor-']);
  });
});

describe('getInfo', () => {
  it('memanggil app_get_info tanpa argumen dan mengembalikan DTO', async () => {
    const info = { version: '0.1.0', dbSchemaVersion: 3, dataDir: 'C:\\data' };
    invokeMock.mockResolvedValueOnce(info);

    const result = await getInfo();

    expect(result).toEqual(info);
    expect(invokeMock.mock.calls[0]).toEqual(['app_get_info']);
  });

  it('meneruskan error sebagai ApiError', async () => {
    invokeMock.mockRejectedValueOnce(new Error('boom'));

    const err = await captureError(getInfo());

    expectSafeInternal(err, ['boom']);
  });
});
