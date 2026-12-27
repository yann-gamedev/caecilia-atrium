/** Semua teks UI Bahasa Indonesia, dikelompokkan per area. */
export const id = {
  error: {
    internal: 'Terjadi kesalahan pada aplikasi.',
  },
  startupError: {
    title: 'Atrium tidak dapat dimulai',
    locked: 'Basis data sedang dipakai proses lain. Tutup proses itu, lalu coba lagi.',
    error: 'Basis data tidak dapat dibuka. Detailnya tercatat di log aplikasi.',
    logLabel: 'Lokasi log',
    logPath: '%LOCALAPPDATA%\\CaeciliaAtrium\\logs',
    retry: 'Coba lagi',
    retrying: 'Mencoba…',
    loading: 'Memuat…',
  },
  errorState: {
    retry: 'Coba lagi',
    retrying: 'Mencoba…',
  },
  /** Awalan untuk pembaca layar, karena jenis toast terlihat hanya dari ikonnya. */
  toast: {
    success: 'Berhasil:',
    error: 'Gagal:',
  },
  time: {
    justNow: 'baru saja',
    minutesAgo: (count: number) => `${count} menit lalu`,
    hoursAgo: (count: number) => `${count} jam lalu`,
    daysAgo: (count: number) => `${count} hari lalu`,
  },
} as const;
