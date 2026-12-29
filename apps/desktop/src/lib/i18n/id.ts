/** Semua teks UI Bahasa Indonesia, dikelompokkan per area. */
export const id = {
  appName: 'Caecilia Atrium',
  nav: {
    label: 'Menu utama',
    home: 'Beranda',
    finance: 'Keuangan',
    tasks: 'Tugas',
    accounts: 'Akun',
    settings: 'Pengaturan',
  },
  topBar: {
    search: 'Cari',
    searchHint: 'Cari… Ctrl+K',
    status: {
      ok: 'Semua berjalan normal',
      warning: 'Ada modul yang perlu diperiksa',
      error: 'Ada yang bermasalah',
    },
  },
  /** Halaman yang isinya belum dibuat. */
  placeholder: {
    title: 'Belum tersedia',
    home: 'Ringkasan harian akan tampil di sini.',
    finance: 'Transaksi dan anggaran akan tampil di sini.',
    tasks: 'Daftar tugas akan tampil di sini.',
    accounts: 'Direktori akun akan tampil di sini.',
  },
  settings: {
    general: 'Umum',
    theme: 'Tema',
    themes: { system: 'Sistem', light: 'Terang', dark: 'Gelap' },
    autostart: 'Jalankan saat Windows mulai',
    startMinimized: 'Mulai di tray',
    startMinimizedHelper: 'Saat dijalankan oleh Windows, jendela tidak dibuka.',
    closeToTray: 'Tutup ke tray',
    closeToTrayHelper: 'Menutup jendela tidak menghentikan aplikasi.',
    timezone: 'Zona waktu',
    weekStart: 'Awal minggu',
    weekStarts: { monday: 'Senin', sunday: 'Minggu' },
  },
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
  sheet: {
    close: 'Tutup',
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
