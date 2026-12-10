# Daftar Tugas Mikro

Setiap tugas ada di file sendiri (`docs/tasks/T-xxx.md`) dan sengaja dibuat kecil: satu hal, sedikit file, dan hanya merujuk bagian spec yang dibutuhkan. Satu tugas = satu sesi agent = satu PR.

## Cara memberi tugas ke agent

Salin prompt ini, ganti ID-nya:

```
Kerjakan tugas T-0xx di repo Caecilia Atrium.
1. Baca AGENTS.md.
2. Baca docs/tasks/T-0xx.md, lalu HANYA file/bagian yang disebut di "Baca (hanya ini)".
3. Kerjakan langkahnya, penuhi semua acceptance criteria, lalu jalankan Definition of Done.
Jangan mengerjakan tugas lain. Jika ada yang ambigu, tulis di docs/progress.md › Pertanyaan.
```

## Aturan pengambilan

- Ambil tugas yang semua **Butuh**-nya sudah `[x]`. Tugas dalam grup yang sama yang tidak saling bergantung boleh dikerjakan paralel di sesi berbeda.
- Ukuran: **S** ≈ 1 sesi singkat (≤ 5 file), **M** ≈ 1 sesi penuh. Tidak ada tugas L: jika terasa L, pecah lagi dan catat di Temuan.
- Status: `[ ]` belum · `[~]` dikerjakan · `[x]` selesai.

Total: **96 tugas** (Phase 0: 39, Phase 1: 57).

## Phase 0 — Foundation

### 0A · Scaffold

| | ID | Tugas | Ukuran | Butuh |
|---|---|---|---|---|
| [x] | [T-001](T-001.md) | Cargo workspace + crate kosong | S | — |
| [x] | [T-002](T-002.md) | Scaffold SvelteKit (adapter-static) | S | T-001 |
| [x] | [T-003](T-003.md) | Integrasi Tauri 2 | S | T-002 |
| [x] | [T-004](T-004.md) | Tooling lint, format, test | S | T-003 |
| [x] | [T-005](T-005.md) | CI GitHub Actions (Windows) | S | T-004 |

### 0B · Tray & lifecycle

| | ID | Tugas | Ukuran | Butuh |
|---|---|---|---|---|
| [x] | [T-006](T-006.md) | Single instance | S | T-003 |
| [x] | [T-007](T-007.md) | Ikon tray + menu | S | T-006 |
| [x] | [T-008](T-008.md) | Tutup window = sembunyi ke tray | S | T-007 |
| [x] | [T-009](T-009.md) | Start minimized tanpa membuat WebView | S | T-008 |

### 0C · Logging

| | ID | Tugas | Ukuran | Butuh |
|---|---|---|---|---|
| [x] | [T-010](T-010.md) | Setup tracing ke file | S | T-003 |
| [x] | [T-011](T-011.md) | Layer redaction log | S | T-010 |

### 0D · Secret & Database

| | ID | Tugas | Ukuran | Butuh |
|---|---|---|---|---|
| [x] | [T-012](T-012.md) | Crate atrium-secrets | S | T-001 |
| [x] | [T-013](T-013.md) | Spike SQLCipher | M | T-001 |
| [x] | [T-014](T-014.md) | Koneksi DB aplikasi | S | T-012, T-013 |
| [x] | [T-015](T-015.md) | Migration runner | S | T-014 |
| [x] | [T-016](T-016.md) | Validasi checksum migrasi | S | T-015 |
| [x] | [T-017](T-017.md) | Writer thread | S | T-015 |
| [x] | [T-018](T-018.md) | Reader pool | S | T-017 |

### 0E · Error & IPC

| | ID | Tugas | Ukuran | Butuh |
|---|---|---|---|---|
| [x] | [T-019](T-019.md) | AppError + ErrorCode | S | T-001 |
| [ ] | [T-020](T-020.md) | State Tauri + command app_get_info | M | T-009, T-016, T-018, T-019, T-011 |
| [ ] | [T-021](T-021.md) | lib/api/client.ts | S | T-020, T-004 |
| [ ] | [T-022](T-022.md) | Capability allowlist command | S | T-020 |
| [ ] | [T-023](T-023.md) | app_get_status + layar error startup | S | T-021, T-022 |

### 0F · Settings

| | ID | Tugas | Ukuran | Butuh |
|---|---|---|---|---|
| [ ] | [T-024](T-024.md) | Repo app_settings | S | T-018 |
| [ ] | [T-025](T-025.md) | Service + command settings | S | T-024, T-022 |
| [ ] | [T-026](T-026.md) | Tema diterapkan sebelum paint pertama | S | T-025, T-009 |
| [ ] | [T-027](T-027.md) | Autostart | S | T-025 |

### 0G · Performa

| | ID | Tugas | Ukuran | Butuh |
|---|---|---|---|---|
| [ ] | [T-028](T-028.md) | Script ukur process group | S | T-009 |
| [ ] | [T-029](T-029.md) | Baseline performa pertama | S | T-028, T-027 |

### 0H · Fondasi UI

| | ID | Tugas | Ukuran | Butuh |
|---|---|---|---|---|
| [ ] | [T-030](T-030.md) | tokens.css + font + base CSS | S | T-002 |
| [ ] | [T-031](T-031.md) | Test kontras warna | S | T-030, T-004 |
| [ ] | [T-032](T-032.md) | i18n + format uang/tanggal | S | T-004 |
| [ ] | [T-033](T-033.md) | Komponen: Button, Card, Badge | S | T-030 |
| [ ] | [T-034](T-034.md) | Komponen form | S | T-033 |
| [ ] | [T-035](T-035.md) | Komponen Sheet + Dialog | S | T-033 |
| [ ] | [T-036](T-036.md) | Komponen feedback | S | T-033 |
| [ ] | [T-037](T-037.md) | AppShell: sidebar + topbar | S | T-034, T-023, T-032 |
| [ ] | [T-038](T-038.md) | Halaman Pengaturan › Umum | S | T-037, T-026, T-027 |
| [ ] | [T-039](T-039.md) | Sambungkan closeToTray + system_quit | S | T-038 |

## Phase 1 — Personal Core

### 1A · Finance backend

| | ID | Tugas | Ukuran | Butuh |
|---|---|---|---|---|
| [ ] | [T-101](T-101.md) | Tipe uang dan tanggal di core | S | T-019 |
| [ ] | [T-102](T-102.md) | Currencies: repo + command | S | T-101, T-022 |
| [ ] | [T-103](T-103.md) | Akun lokal: DTO + validasi | S | T-102 |
| [ ] | [T-104](T-104.md) | Akun lokal: repo + service | S | T-103, T-018 |
| [ ] | [T-105](T-105.md) | Akun lokal: command + api TS | S | T-104 |
| [ ] | [T-106](T-106.md) | Seed kategori default (migrasi 0002) | S | T-015 |
| [ ] | [T-107](T-107.md) | Kategori: repo + service + command | S | T-106, T-105 |
| [ ] | [T-108](T-108.md) | Transaksi: DTO + aturan validasi | S | T-103 |
| [ ] | [T-109](T-109.md) | Transaksi: repo CRUD | S | T-108, T-107 |
| [ ] | [T-110](T-110.md) | Transaksi: list ber-cursor + filter | S | T-109 |
| [ ] | [T-111](T-111.md) | Transaksi: service + command | S | T-110 |
| [ ] | [T-112](T-112.md) | Ringkasan periode | S | T-111 |
| [ ] | [T-113](T-113.md) | Per kategori + seri harian | S | T-112 |
| [ ] | [T-114](T-114.md) | Budget: CRUD | S | T-107 |
| [ ] | [T-115](T-115.md) | Status budget | S | T-114, T-112 |

### 1B · Finance UI

| | ID | Tugas | Ukuran | Butuh |
|---|---|---|---|---|
| [ ] | [T-116](T-116.md) | Komponen Money + MoneyInput | S | T-032, T-034 |
| [ ] | [T-117](T-117.md) | Kerangka halaman Keuangan | S | T-037 |
| [ ] | [T-118](T-118.md) | List transaksi | S | T-117, T-111, T-116, T-036 |
| [ ] | [T-119](T-119.md) | Filter transaksi | S | T-118 |
| [ ] | [T-120](T-120.md) | Sheet catat/edit transaksi | M | T-118, T-035 |
| [ ] | [T-121](T-121.md) | Hapus transaksi | S | T-120 |
| [ ] | [T-122](T-122.md) | Tab Akun | S | T-117, T-105, T-116 |
| [ ] | [T-123](T-123.md) | Tab Kategori | S | T-117, T-107 |
| [ ] | [T-124](T-124.md) | Tab Budget | S | T-117, T-115 |
| [ ] | [T-125](T-125.md) | Komponen chart SVG | M | T-030 |
| [ ] | [T-126](T-126.md) | Tab Laporan | S | T-113, T-125, T-117 |

### 1C · Tasks

| | ID | Tugas | Ukuran | Butuh |
|---|---|---|---|---|
| [ ] | [T-130](T-130.md) | Tasks: DTO, validasi, logika view | S | T-101 |
| [ ] | [T-131](T-131.md) | Tasks: repo CRUD + soft delete | S | T-130, T-018 |
| [ ] | [T-132](T-132.md) | Label task | S | T-131 |
| [ ] | [T-133](T-133.md) | Tasks: list + filter + cursor | S | T-132 |
| [ ] | [T-134](T-134.md) | Tasks: command + api + counts | S | T-133, T-022 |
| [ ] | [T-135](T-135.md) | Halaman Tugas: layout + list | S | T-134, T-037 |
| [ ] | [T-136](T-136.md) | Quick add task | S | T-135 |
| [ ] | [T-137](T-137.md) | Sheet detail task | S | T-135, T-035 |
| [ ] | [T-138](T-138.md) | Kelola label | S | T-135 |
| [ ] | [T-139](T-139.md) | Reminder: repo + command | S | T-134 |
| [ ] | [T-140](T-140.md) | Scheduler reminder | S | T-139 |
| [ ] | [T-141](T-141.md) | Notifikasi native + reminder terlewat | S | T-140 |

### 1D · Direktori Akun

| | ID | Tugas | Ukuran | Butuh |
|---|---|---|---|---|
| [ ] | [T-150](T-150.md) | Direktori akun: DTO + detektor secret | S | T-101 |
| [ ] | [T-151](T-151.md) | Direktori akun: repo + command | S | T-150, T-022 |
| [ ] | [T-152](T-152.md) | Halaman Akun | S | T-151, T-037 |

### 1E · Beranda

| | ID | Tugas | Ukuran | Butuh |
|---|---|---|---|---|
| [ ] | [T-160](T-160.md) | Beranda: grid + StatHero + aksi cepat | S | T-112, T-037, T-116 |
| [ ] | [T-161](T-161.md) | Beranda: transaksi, akun, chart 7 hari | S | T-160, T-118, T-122, T-125 |
| [ ] | [T-162](T-162.md) | Beranda: tugas hari ini, budget, auto-refresh | S | T-161, T-135, T-124 |

### 1F · Data

| | ID | Tugas | Ukuran | Butuh |
|---|---|---|---|---|
| [ ] | [T-170](T-170.md) | Penulis CSV | S | T-101 |
| [ ] | [T-171](T-171.md) | Command ekspor + UI | S | T-170, T-111, T-134, T-038 |
| [ ] | [T-172](T-172.md) | Backup terenkripsi | S | T-018, T-171 |
| [ ] | [T-173](T-173.md) | Restore dengan verifikasi | M | T-172 |
| [ ] | [T-174](T-174.md) | Hapus data per modul | S | T-171 |
| [ ] | [T-175](T-175.md) | Impor CSV: parser + mapping + fingerprint | S | T-108 |
| [ ] | [T-176](T-176.md) | Impor CSV: preview | S | T-175, T-111 |
| [ ] | [T-177](T-177.md) | Impor CSV: commit | S | T-176 |
| [ ] | [T-178](T-178.md) | Impor CSV: wizard UI | M | T-177, T-117 |

### 1G · Kualitas & gate

| | ID | Tugas | Ukuran | Butuh |
|---|---|---|---|---|
| [ ] | [T-180](T-180.md) | Generator dataset sintetis | S | T-111, T-134 |
| [ ] | [T-181](T-181.md) | Benchmark skala | S | T-180, T-113, T-133 |
| [ ] | [T-182](T-182.md) | Command palette (navigasi) | S | T-037, T-035 |
| [ ] | [T-183](T-183.md) | Gate Phase 1 | S | T-162, T-178, T-173, T-174, T-152, T-141, T-181, T-182 |

## Setelah Phase 1 (belum dipecah)

- **T-090** Spike rmcp: smoke test `tools/list` + `tools/call` dengan satu tool dummy, lalu kunci versi exact (ADR-010).
- **Phase 2 — Asisten AI:** API key di Credential Manager, `atrium-ai` (trait + adapter Anthropic streaming), provider manager UI, chat UI + indikator konteks, `atrium-tools` registry + permission, usage logging, binary `atrium-mcp`.
- **Phase 3 — Ekosistem:** Google Calendar (OAuth PKCE loopback), GitHub, listener sync + pairing, Android companion.

Phase 2 dipecah dengan pola yang sama setelah gate T-183 lulus.
