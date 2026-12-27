# Design System — Caecilia Atrium

Arah visual: **Apple-style minimal, permukaan solid**. Referensi tata letaknya adalah dashboard fintech yang dikirim pemilik produk (sidebar kiri, top bar, angka hero, chart, quick actions, daftar transaksi di kanan). Yang diambil hanya **struktur, hierarki, dan ritmenya**. Efek transparansinya tidak dipakai.

## 1. Prinsip

1. **Solid, bukan kaca.** Setiap permukaan memakai warna opak dari token. Kedalaman dibangun lewat beda tingkat warna surface dan border 1px, bukan blur atau bayangan tebal.
2. **Angka adalah pahlawan.** Saldo, total, dan sisa budget tampil besar dengan `tabular-nums`. Label kecil di atasnya, konteks (perubahan %, periode) di bawahnya.
3. **Satu aksen.** Biru sistem hanya untuk aksi utama, item aktif, dan garis chart. Hijau/merah hanya untuk arah uang dan status, tidak untuk dekorasi.
4. **Tenang.** Ruang kosong lega, tanpa ornamen, maksimal satu tombol primary per area.
5. **Jujur soal data.** Data cache menampilkan sumber dan "terakhir sinkron". Data tidak tersedia ditulis "Tidak tersedia", bukan 0.

### Dilarang (ADR-011)

`backdrop-filter`, `filter: blur()` untuk dekorasi, background glow/radial gradient, kartu bergradien, gradien teks, bayangan berwarna, neon, `opacity` < 1 pada permukaan kontainer, logo merek pihak ketiga (Visa, Spotify, dll.), avatar foto stok, dan emoji sebagai ikon.

### Dari referensi: ambil vs ganti

| Elemen referensi | Di Atrium |
|---|---|
| Panel aplikasi semi-transparan di atas background bercahaya | Window penuh dengan `--bg` solid; sidebar `--surface-sunken` |
| Kartu bank bergradien dengan logo Visa/Mastercard | Kartu **akun lokal** solid (`--surface`), dengan ikon tipe akun (Lucide) dan saldo |
| Area chart dengan gradien ke transparan | Garis aksen 2px + isi area warna solid `--accent-tint` |
| Logo merchant di daftar transaksi | Lingkaran 32px berisi ikon kategori dengan warna kategori (solid tint) |
| Tombol "Send Money" biru solid | Dipertahankan sebagai pola tombol primary ("Catat Transaksi") |
| Tombol sekunder abu-abu bulat | Dipertahankan: `Button variant="secondary"` |
| Hierarki "Total Balance → $46,890.75 → +2.1% today" | Dipertahankan persis sebagai komponen `StatHero` |

## 2. Token

Semua nilai ada di `apps/desktop/src/lib/design/tokens.css`. Komponen hanya boleh memakai variabel; hex di dalam komponen dilarang. Tema diatur lewat `<html data-theme="light|dark">`, dengan `system` mengikuti `prefers-color-scheme`.

### 2.1 Warna

| Token | Light | Dark | Pemakaian |
|---|---|---|---|
| `--bg` | `#F5F5F7` | `#0B0C0F` | Latar window |
| `--surface-sunken` | `#EDEDF0` | `#111318` | Sidebar, area input |
| `--surface` | `#FFFFFF` | `#17191F` | Card |
| `--surface-raised` | `#FFFFFF` | `#1E2129` | Popover, dialog, item list saat hover |
| `--border` | `#E3E3E8` | `#262A33` | Border card 1px |
| `--border-strong` | `#C7C7CC` | `#363B47` | Border input, divider tegas |
| `--text` | `#1D1D1F` | `#F2F2F5` | Teks utama |
| `--text-secondary` | `#6E6E73` | `#9A9DA6` | Label, metadata |
| `--text-tertiary` | `#8A8A8F` | `#6B6F7A` | Placeholder, sumbu chart |
| `--accent` | `#0071E3` | `#0A84FF` | Item nav aktif, garis chart, teks beraksen |
| `--accent-hover` | `#0062C4` | `#3395FF` | |
| `--accent-solid` | `#0071E3` | `#0071E3` | Latar tombol primary, di bawah `--on-accent` |
| `--accent-solid-hover` | `#0062C4` | `#0062C4` | Latar tombol primary saat hover |
| `--accent-tint` | `#E8F1FC` | `#132235` | Latar nav aktif, isi area chart, badge info |
| `--on-accent` | `#FFFFFF` | `#FFFFFF` | Teks di atas `--accent-solid` |
| `--positive` | `#1E8E3E` | `#30D158` | Income, budget aman |
| `--positive-tint` | `#E6F4EA` | `#12261A` | |
| `--negative` | `#D70015` | `#FF453A` | Expense, error, budget lewat |
| `--negative-tint` | `#FCE8E8` | `#2D1515` | |
| `--warning` | `#B25000` | `#FF9F0A` | Budget ≥ 80%, data stale |
| `--warning-tint` | `#FFF1E0` | `#2D2010` | |
| `--focus-ring` | `#0071E3` | `#0A84FF` | Outline 2px offset 2px |

Semua tint sudah berupa warna solid (hasil campuran di atas surface), bukan rgba. Kombinasi teks dan latar wajib lolos WCAG AA (4.5:1 untuk teks normal). T-031 menyertakan test kontras otomatis untuk pasangan `--text*` di atas `--bg`, `--surface`, dan `--surface-raised`, serta `--on-accent` di atas `--accent-solid`. `--text-tertiary` cukup 3:1 karena hanya untuk placeholder dan sumbu.

**Palet kategori** (untuk ikon dan chart kategori; 8 warna, diputar sesuai `sortOrder`): `#0A84FF #30D158 #FF9F0A #FF453A #BF5AF2 #64D2FF #FFD60A #AC8E68`. Di light theme, warna yang sama dipakai sebagai ikon di atas tint 12% yang sudah dihitung menjadi hex.

### 2.2 Tipografi

Font: `"Inter Variable", "Segoe UI Variable", system-ui, sans-serif`. Angka selalu memakai `font-variant-numeric: tabular-nums`.

| Token | Ukuran / line-height / berat | Pemakaian |
|---|---|---|
| `--type-hero` | 34 / 40 / 650, letter-spacing −0.02em | Angka hero (saldo, total bulan ini) |
| `--type-title` | 22 / 28 / 600 | Judul halaman ("Akun Saya") |
| `--type-headline` | 15 / 20 / 600 | Judul card ("Transaksi Terbaru") |
| `--type-body` | 14 / 20 / 400 | Teks umum, isi list |
| `--type-body-strong` | 14 / 20 / 550 | Nama item list, nominal di list |
| `--type-caption` | 12 / 16 / 450 | Tanggal, metadata, label sumbu |
| `--type-label` | 13 / 18 / 500 | Label form, item nav |

Huruf kapital semua (all caps) dan letter-spacing lebar untuk label **tidak dipakai**.

### 2.3 Ruang, radius, bayangan, gerak

- Spasi kelipatan 4: `--space-1: 4px` … `--space-2: 8`, `-3: 12`, `-4: 16`, `-5: 20`, `-6: 24`, `-8: 32`, `-10: 40`.
- Padding card 20px. Jarak antar-card 16px. Padding halaman 24px.
- Radius: `--radius-sm: 8px` (input, badge, tombol kecil), `--radius-md: 12px` (tombol, item list), `--radius-lg: 16px` (card), `--radius-xl: 20px` (dialog), `--radius-full` (pill, avatar).
- Bayangan: hanya `--shadow-pop: 0 8px 24px rgba(0,0,0,.12)` (light) / `rgba(0,0,0,.5)` (dark), khusus popover dan dialog. Card tidak memakai bayangan, cukup border.
- Gerak: `--dur-fast: 120ms`, `--dur: 180ms`, easing `cubic-bezier(.2,.8,.2,1)`. Yang dianimasikan hanya opacity, transform, dan warna. Semuanya mati saat `prefers-reduced-motion: reduce`.

## 3. Layout aplikasi (AppShell)

```
┌──────────────────────────────────────────────────────────────────────────┐
│ Sidebar 232px          │ TopBar 56px: [Search ⌘K........]   [status] [⚙] │
│ (surface-sunken)       ├─────────────────────────────────────────────────┤
│  ◆ Caecilia Atrium     │ Konten (padding 24, max-width 1280, rata kiri)  │
│                        │                                                 │
│  ▣ Beranda      ← aktif│                                                 │
│  ◫ Keuangan            │                                                 │
│  ☑ Tugas               │                                                 │
│  ◷ Kalender            │                                                 │
│  ⌂ Akun                │                                                 │
│  ── (modul Phase 2+) ──│                                                 │
│  ⟨⟩ Developer          │                                                 │
│  ◔ Pemakaian AI        │                                                 │
│  ✦ Asisten             │                                                 │
│  ▭ Perangkat           │                                                 │
│                        │                                                 │
│  ⚙ Pengaturan (bawah)  │                                                 │
└──────────────────────────────────────────────────────────────────────────┘
```

- Window minimum 1100 × 700. Di bawah 1280px lebar, kolom kanan Home turun ke bawah.
- Item nav: tinggi 36px, radius 10px, ikon 18px + label. Item aktif memakai latar `--accent-tint`, ikon `--accent`, dan teks `--text` (teks `--accent` di atas tint hanya 4,12:1 di tema terang).
- Modul yang dinonaktifkan di Settings disembunyikan dari sidebar. Modul Phase 2+ tidak muncul sampai tugasnya ada.
- TopBar: search membuka command palette (navigasi + cari transaksi/tugas). Di kanan ada indikator status (titik hijau/kuning/merah + tooltip) dan pintasan pengaturan. Tidak ada avatar dan tidak ada lonceng notifikasi palsu.
- Title bar memakai dekorasi native Windows (tidak custom) agar ringan dan aksesibel.

## 4. Halaman Beranda (adaptasi langsung dari referensi)

```
Ringkasan                                          [+ Catat Transaksi]
┌─────────────────────────────────┬───────────────┬────────────────────────┐
│ StatHero                        │ Kartu Akun ×2 │ Transaksi Terbaru  Lihat│
│ Pengeluaran bulan ini           │ (akun lokal   │ ● Makan   Kopi   −Rp…  │
│ Rp 3.240.000                    │  teratas,     │   7 Des                │
│ ▲ 8% dari bulan lalu (negative) │  saldo besar) │ ● Gaji           +Rp…  │
├─────────────────────────────────┤               │ … 5 baris              │
│ Pengeluaran 7 hari (AreaChart)  │               ├────────────────────────┤
│ Sen … Min                       │               │ Tugas Hari Ini         │
├─────────────────────────────────┴───────────────┤ ☐ … 5 baris            │
│ Aksi Cepat: [Catat Transaksi] [Tambah Tugas] [Budget] [Ekspor]           │
├──────────────────────────────────────────────────┴────────────────────────┤
│ Budget aktif: ProgressBar per budget (ok / warning / over)                │
└───────────────────────────────────────────────────────────────────────────┘
```

Grid 12 kolom: kolom kiri 5, tengah 3, kanan 4. Semua card memakai `--surface` dengan border dan `--radius-lg`.

## 5. Daftar layar Phase 0–1

| Route | Isi | Komponen kunci |
|---|---|---|
| `/` | Beranda (§4) | StatHero, AccountCard, AreaChart, TransactionRow, TaskRow, BudgetProgress, QuickActions |
| `/finance` | Tab: Transaksi · Akun · Kategori · Budget · Laporan | SegmentedControl, DataList dengan infinite scroll, FilterBar |
| `/finance` → Catat | Sheet kanan (480px): Tipe (segmented Pengeluaran/Pemasukan), Nominal (input besar, format otomatis), Kategori, Akun, Tanggal, Catatan. Bisa disimpan dengan ⌘/Ctrl+Enter | Sheet, MoneyInput, Select, DatePicker |
| `/finance` → Laporan | Rentang (Minggu/Bulan/Kustom), SummaryCards (Income/Expense/Net), BarChart per kategori, DailySeries | |
| `/tasks` | Sidebar kecil: Inbox · Hari ini · Mendatang · Terlambat · Selesai · Label. List di tengah, detail di sheet kanan | TaskRow (checkbox bulat, judul, due chip, prioritas titik warna), QuickAdd di atas list |
| `/accounts` | Grid card per kategori + search + filter tag. Ada banner info "Bukan password manager" yang tidak bisa ditutup permanen | ServiceAccountCard, TagInput |
| `/settings` | Grup: Umum (tema, autostart, tray), Modul, Privasi, Data (ekspor, backup, restore, hapus modul), Tentang | SettingsRow, Toggle, DangerZone |

## 6. Komponen dasar (`lib/components/ui`)

| Komponen | Varian / state wajib |
|---|---|
| `Button` | primary, secondary, ghost, danger · sm (32px) / md (36px) / lg (44px) · hover, active, focus-visible, disabled, loading |
| `Card` | default · `interactive` (hover `--surface-raised`) · slot header (judul + aksi "Lihat semua") |
| `StatHero` | label, value (Money), delta (`{ pct, direction, tone }`), caption |
| `Money` | Format `id-ID`: `Rp 15.000`; minus untuk expense di list; warna sesuai tone; `tabular-nums` |
| `Input`, `MoneyInput`, `Select`, `DatePicker`, `Textarea`, `Toggle`, `Checkbox`, `SegmentedControl` | label terlihat, helper/error text, disabled, focus ring |
| `Badge` | neutral, accent, positive, negative, warning |
| `Sheet`, `Dialog` | Fokus terkunci di dalam, Esc menutup, pemicu mendapat fokus kembali |
| `EmptyState` | Ikon 32px, judul, satu kalimat, satu aksi |
| `ErrorState` | Pesan dari `AppErrorDTO.message`, tombol Coba lagi jika `retryable` |
| `Skeleton` | Blok solid `--surface-sunken` dengan shimmer halus (mati saat reduced motion) |
| `Toast` | Pojok kanan bawah, 4 detik, maksimal 3 bertumpuk, `aria-live="polite"` |
| `StaleBadge` | "Terakhir sinkron 12 menit lalu", berwarna warning jika > 24 jam |

## 7. Teks UI dan format

- Bahasa Indonesia yang singkat dan langsung. Tombol memakai kata kerja ("Simpan", "Catat Transaksi"), bukan "OK".
- Uang: `Rp 1.250.000` (tanpa desimal untuk IDR). Mata uang lain mengikuti exponent, mis. `US$12,50`.
- Tanggal di list: `7 Des`. Tanggal lengkap: `Senin, 7 Desember 2026`. Waktu relatif dipakai hanya di bawah 7 hari ("2 jam lalu").
- Empty state Finance: "Belum ada transaksi" lalu "Catat transaksi pertama untuk melihat ringkasan di sini." dengan tombol [Catat Transaksi].
- Notifikasi reminder default **tanpa isi sensitif**: "Pengingat tugas" + "Buka Atrium untuk melihat detail" (IF-003). Judul task ditampilkan hanya jika `notificationsShowContent = true`.

## 8. Aksesibilitas (NFR-014)

- Semua fungsi bisa diakses lewat keyboard. Urutan tab logis. Fokus terlihat (`--focus-ring`).
- Pintasan: `Ctrl+K` command palette, `Ctrl+N` catat transaksi (di Finance) atau tambah tugas (di Tasks), `Ctrl+,` pengaturan.
- Ikon tanpa label wajib punya `aria-label`. Chart punya ringkasan teks (`<desc>` + tabel tersembunyi untuk screen reader).
- Warna bukan satu-satunya penanda: expense juga ditandai tanda minus, budget lewat juga diberi teks "Lewat".
- UI tetap utuh saat skala teks Windows 150%.
