export const internalErrorMessage = 'Terjadi kesalahan pada aplikasi.';

export const startupError = {
  title: 'Atrium tidak dapat dimulai',
  locked: 'Basis data sedang dipakai proses lain. Tutup proses itu, lalu coba lagi.',
  error: 'Basis data tidak dapat dibuka. Detailnya tercatat di log aplikasi.',
  logLabel: 'Lokasi log',
  logPath: '%LOCALAPPDATA%\\CaeciliaAtrium\\logs',
  retry: 'Coba lagi',
  retrying: 'Mencoba…',
  loading: 'Memuat…',
} as const;
