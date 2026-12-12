export const errorCodes = [
  'VALIDATION_FAILED',
  'NOT_FOUND',
  'CONFLICT',
  'CATEGORY_TYPE_MISMATCH',
  'CURRENCY_INACTIVE',
  'IN_USE',
  'DB_LOCKED',
  'DB_UNAVAILABLE',
  'MIGRATION_CHECKSUM_MISMATCH',
  'SECRET_STORE_UNAVAILABLE',
  'BACKUP_FAILED',
  'RESTORE_INTEGRITY_FAILED',
  'EXPORT_FAILED',
  'SETTING_NOT_ALLOWED',
  'MODULE_DISABLED',
  'INTERNAL',
] as const;

export type ErrorCode = (typeof errorCodes)[number];

export type AppErrorDTO = {
  code: ErrorCode;
  message: string;
  requestId: string;
  retryable: boolean;
  field?: string;
};
