import { invoke } from '@tauri-apps/api/core';
import { internalErrorMessage } from '../i18n/id';
import { errorCodes, type AppErrorDTO } from '../types/error';

export class ApiError extends Error {
  readonly dto: AppErrorDTO;

  constructor(dto: AppErrorDTO) {
    super(dto.message);
    this.name = 'ApiError';
    this.dto = dto;
  }
}

function isAppError(value: unknown): value is AppErrorDTO {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return false;
  const dto = value as Record<string, unknown>;
  return (
    errorCodes.some((code) => code === dto.code) &&
    typeof dto.message === 'string' &&
    typeof dto.requestId === 'string' &&
    typeof dto.retryable === 'boolean' &&
    (dto.field === undefined || typeof dto.field === 'string')
  );
}

export async function call<T>(cmd: string, input?: unknown): Promise<T> {
  try {
    return input === undefined ? await invoke<T>(cmd) : await invoke<T>(cmd, { input });
  } catch (error) {
    if (isAppError(error)) throw new ApiError(error);

    // Galat di luar kontrak IPC bisa berisi detail internal aplikasi.
    throw new ApiError({
      code: 'INTERNAL',
      message: internalErrorMessage,
      requestId: crypto.randomUUID(),
      retryable: false,
    });
  }
}
