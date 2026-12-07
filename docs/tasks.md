# Daftar Tugas — Phase 0 dan Phase 1

Aturan (ADR-012): satu tugas = satu PR = satu sesi agent. Kerjakan berurutan sesuai kolom **Butuh**. Jangan mengerjakan sesuatu yang termasuk tugas lain. Jika menemukan hal yang perlu diubah di luar cakupan, catat di `docs/progress.md` bagian "Temuan" lalu lanjutkan.

Setiap tugas selesai jika: semua **AC** lulus + checklist Definition of Done di `AGENTS.md` terpenuhi + satu baris ditambahkan di `docs/progress.md`.

Status: `[ ]` belum · `[~]` sedang dikerjakan · `[x]` selesai. Agent mengubah status di file ini dalam PR tugasnya.

---

## Phase 0 — Foundation

### [ ] T-001 Scaffold monorepo
- **Butuh:** —
- **Cakupan:** Cargo workspace root, `rust-toolchain.toml`, pnpm workspace, `apps/desktop` (SvelteKit + adapter-static + Tauri 2), crate kosong `atrium-core`/`atrium-db`/`atrium-secrets`, `.gitignore`, `.editorconfig`, script di §5 `docs/structure.md`, CI GitHub Actions (windows-latest: fmt, clippy, test, svelte-check).
- **AC:**
  1. `pnpm install && pnpm dev` membuka window kosong berjudul "Caecilia Atrium".
  2. Semua perintah di `docs/structure.md` §5 berjalan tanpa error.
  3. Versi dependensi sesuai ADR-017 dan terkunci di lockfile.
  4. Bundle identifier `dev.yanndev.caecilia.atrium`.
- **Ref:** ADR-002, ADR-003, ADR-014, ADR-017

### [ ] T-002 Tray dan lifecycle window
- **Butuh:** T-001
- **Cakupan:** Ikon tray + menu (Buka Dashboard, Sinkronkan Sekarang [disabled di Phase 0–1], Pengaturan, Keluar). Klik kiri tray membuka window. Menutup window menyembunyikannya ke tray (sesuai setting `closeToTray`). Single-instance: instance kedua memfokuskan window yang sudah ada.
- **AC:** FR-002, FR-003, IF-002 terpenuhi. Setelah "Keluar" tidak ada proses `caecilia-atrium` atau WebView2 milik app yang tersisa (dicek di Task Manager / `Get-Process`).
- **Ref:** `srs.md` UC-01

### [ ] T-003 Autostart
- **Butuh:** T-002, T-009
- **Cakupan:** tauri-plugin-autostart dengan argumen `--minimized`. Jika dijalankan dengan argumen itu, window tidak dibuat sampai user membukanya dari tray (WebView tidak di-load, untuk menghemat RAM). Command `system_set_autostart`.
- **AC:** AC-001, AC-002, FR-001, FR-004.

### [ ] T-004 Logging terstruktur + redaction
- **Butuh:** T-001
- **Cakupan:** `tracing` + `tracing-appender` (file rolling harian di `%LOCALAPPDATA%\CaeciliaAtrium\logs`, simpan maksimal 7 file). Layer redaction untuk field bernama `token`, `key`, `secret`, `password`, `authorization`, `note`, `description`, `prompt`, `content`. Correlation `request_id` per command IPC.
- **AC:** Unit test: event log dengan field-field tersebut menghasilkan `[REDACTED]`. Tidak ada log ke stdout di build release. SEC-007, NFR-015.

### [ ] T-005 Secret store + buka DB terenkripsi (spike)
- **Butuh:** T-001
- **Cakupan:** `atrium-secrets` (get/set/delete via `keyring`). Di `atrium-db/connection.rs`: buat atau ambil kunci 32 byte, buka DB `%APPDATA%\CaeciliaAtrium\atrium.db` dengan `PRAGMA key`, lalu set PRAGMA standar (lihat `contracts/README.md`).
- **AC:**
  1. File DB tidak bisa dibuka dengan SQLite biasa (header bukan `SQLite format 3`).
  2. Kunci tidak ada di file mana pun di folder data (test: grep hex kunci → 0 hasil).
  3. Laporan spike di `docs/progress.md`: waktu build, waktu buka DB, RAM tambahan.
  4. **Jika SQLCipher gagal di-build, hentikan tugas dan laporkan. Jangan fallback.**
- **Ref:** ADR-004, SEC-001, SEC-002, DB-AC-05

### [ ] T-006 Migration runner
- **Butuh:** T-005
- **Cakupan:** Embed `contracts/db/migrations/*.sql` dengan `include_str!` (diurutkan berdasarkan nomor). Jalankan migrasi dalam transaksi. Isi `schema_migrations(version, name, checksum, applied_at)`. Validasi checksum migrasi lama saat start.
- **AC:**
  1. DB kosong menjadi 33 tabel (test).
  2. Menjalankan dua kali tidak mengubah apa pun (idempoten).
  3. Mengubah isi migrasi yang sudah diterapkan → `MIGRATION_CHECKSUM_MISMATCH` dan app menampilkan layar error, bukan crash.
  4. `PRAGMA foreign_key_check` mengembalikan 0 baris. DB-AC-01, DB-AC-02.

### [ ] T-007 Writer queue + reader pool
- **Butuh:** T-006
- **Cakupan:** Satu thread writer yang menerima closure lewat channel (`tokio::sync::oneshot` untuk hasil). Maksimal 2 koneksi reader. API `db.read(|conn| ..)` / `db.write(|tx| ..)`. Semua write berjalan di dalam transaksi.
- **AC:** Test konkuren: 1000 write dari 8 task tokio tanpa `SQLITE_BUSY` dan tanpa kehilangan data. Read tidak terblokir oleh write panjang (WAL).

### [ ] T-008 Error model + kerangka IPC + capability
- **Butuh:** T-007, T-004
- **Cakupan:** `AppError` + `ErrorCode` di `atrium-core` sesuai `docs/ipc-commands.md` §1. Konversi ke `AppErrorDTO`. Wrapper `lib/api/client.ts` (mapping error, generic typed invoke). `capabilities/main-window.json` hanya berisi command yang terdaftar. Command `app_get_info`, `app_get_status`.
- **AC:** Test bahwa error rusqlite tidak pernah bocor mentah ke DTO (pesan aman, tanpa SQL). Invoke command yang tidak terdaftar ditolak oleh Tauri. API-AC-01.

### [ ] T-009 Settings
- **Butuh:** T-008
- **Cakupan:** Service + repo `app_settings` dengan allowlist key sesuai `SettingsDTO` + default. Command `settings_get`, `settings_update`.
- **AC:** Key di luar allowlist → `SETTING_NOT_ALLOWED`. Default terbaca di DB baru. Tema tersimpan dan diterapkan sebelum paint pertama (tidak ada kedipan tema).

### [ ] T-010 Harness performa
- **Butuh:** T-003
- **Cakupan:** `scripts/perf/measure-process-group.ps1`: cari PID app + semua child (termasuk `msedgewebview2.exe` milik app via parent PID), sampling working set dan CPU setiap 5 detik, output CSV + ringkasan P95. Mode `tray`, `dashboard`.
- **AC:** Laporan pertama dicatat di `docs/progress.md` dan dibandingkan dengan NFR-001/002/004 (lulus/gagal ditulis apa adanya). AC-015.

### [ ] T-011 Design tokens + AppShell
- **Butuh:** T-009
- **Cakupan:** `tokens.css` (semua token di `docs/design-system.md` §2), font Inter lokal, komponen `ui/` dasar (Button, Card, Input, Toggle, SegmentedControl, Badge, EmptyState, ErrorState, Skeleton, Toast), AppShell (sidebar + topbar) dengan route kosong untuk modul Phase 1, halaman Settings › Umum.
- **AC:**
  1. Test kontras WCAG AA untuk pasangan teks/latar lulus di kedua tema.
  2. `grep -R "backdrop-filter\|linear-gradient\|radial-gradient" apps/desktop/src` → 0 hasil.
  3. Navigasi keyboard penuh di sidebar.
  4. Tidak ada hex warna di luar `tokens.css`.

---

## Phase 1 — Personal Core

### [ ] T-101 Finance: currencies + akun lokal
- **Butuh:** T-008
- **Cakupan:** Service + repo + command `finance_list_currencies`, `finance_*_account`. `balanceMinor` = opening + income − expense (query agregat, bukan loop).
- **AC:** FR-018. Akun dengan currency nonaktif ditolak. Test saldo dengan 3 transaksi.

### [ ] T-102 Finance: kategori
- **Butuh:** T-101
- **Cakupan:** CRUD kategori + seed default saat DB pertama dibuat (Pengeluaran: Makan & Minum, Transportasi, Belanja, Tagihan, Hiburan, Pendidikan, Kesehatan, Lainnya. Pemasukan: Gaji/Uang Saku, Freelance, Hadiah, Lainnya), sebagai migrasi data `0002_seed_categories.sql` dengan UUID tetap.
- **AC:** FR-013. Hapus kategori yang masih dipakai → `IN_USE`.

### [ ] T-103 Finance: transaksi (service)
- **Butuh:** T-102
- **Cakupan:** CRUD + list ber-cursor + filter sesuai `TransactionFilter`. Validasi lengkap (`ipc-commands.md` §3).
- **AC:** FR-011, FR-012, AC-003. Pagination stabil (urutan `transaction_date DESC, id DESC`, tidak ada baris dobel atau hilang antarhalaman). Uang tidak pernah melewati float (review + test nominal besar 9.007.199.254.740.991).

### [ ] T-104 Finance: UI transaksi
- **Butuh:** T-103, T-011
- **Cakupan:** Tab Transaksi (list, FilterBar, infinite scroll), Sheet "Catat Transaksi" dengan MoneyInput, edit/hapus (konfirmasi), komponen `Money`, `lib/format` + test Vitest.
- **AC:** UC-02 alur utama dan alternatif. Feedback simpan ≤ 150 ms di dataset kecil (NFR-007). Empty state sesuai design-system §7.

### [ ] T-105 Finance: ringkasan + seri harian + per kategori
- **Butuh:** T-103
- **Cakupan:** `finance_get_summary`, `finance_get_spending_by_category`, `finance_get_daily_series` lewat query agregat ber-index.
- **AC:** FR-014, FR-015, AC-004 (batas tanggal inklusif, minggu mulai Senin sesuai setting). Beda mata uang tidak dijumlahkan.

### [ ] T-106 Finance: budget
- **Butuh:** T-105
- **Cakupan:** CRUD budget + `finance_get_budget_status` + UI tab Budget (BudgetProgress ok/warning/over).
- **AC:** FR-016, FR-017. Budget kategori NULL menghitung semua expense. Test batas 80% dan 100%.

### [ ] T-107 Finance: UI akun, kategori, laporan
- **Butuh:** T-104, T-106
- **Cakupan:** Tab Akun, Kategori, Laporan (SummaryCards, BarChart per kategori, AreaChart harian, komponen chart SVG).
- **AC:** Chart punya ringkasan teks untuk screen reader. Tidak ada library chart (ADR-015).

### [ ] T-108 Tasks: service
- **Butuh:** T-008
- **Cakupan:** Semua command Tasks kecuali reminder. View `inbox/today/upcoming/overdue/completed` dihitung di Rust berdasarkan timezone setting.
- **AC:** FR-022, FR-023, FR-024. Reopen mengosongkan `completedAt`. Soft delete tidak muncul di list.

### [ ] T-109 Tasks: UI
- **Butuh:** T-108, T-011
- **Cakupan:** Halaman Tasks (`design-system.md` §5), QuickAdd (Enter untuk simpan), sheet detail, label.
- **AC:** Semua aksi bisa lewat keyboard. AC-005 untuk Tasks (offline).

### [ ] T-110 Tasks: reminder + notifikasi native
- **Butuh:** T-108
- **Cakupan:** Scheduler ringan: satu timer tokio ke reminder `pending` terdekat (bukan polling tiap detik). Dihitung ulang saat ada perubahan. Notifikasi via tauri-plugin-notification. Isi notifikasi mengikuti `notificationsShowContent`.
- **AC:** FR-025, IF-003. Reminder terlewat saat app mati dikirim sekali saat start (maksimal 1 notifikasi gabungan). Tidak ada CPU idle > 0,5% karena scheduler.

### [ ] T-111 Account Directory
- **Butuh:** T-008, T-011
- **Cakupan:** Service + command + UI `/accounts`. Heuristik penolak secret (`ipc-commands.md` §5).
- **AC:** FR-030 sampai FR-033. Test: catatan berisi `password: abc123` ditolak.

### [ ] T-112 Beranda
- **Butuh:** T-105, T-106, T-109
- **Cakupan:** Layout `design-system.md` §4. Refetch saat event `finance://changed` atau `tasks://changed`.
- **AC:** Beranda terbuka ≤ 3 detik P95 (warm, NFR-006). Semua card punya skeleton, empty, dan error state.

### [ ] T-113 Ekspor CSV
- **Butuh:** T-103, T-108
- **Cakupan:** `data_export_csv` (UTF-8 dengan BOM agar terbaca Excel, kolom bahasa Inggris snake_case, nominal dalam minor unit + kolom `amount_display`).
- **AC:** FR-007. Catatan yang mengandung koma, kutip, atau baris baru tetap valid (test).

### [ ] T-114 Backup + restore
- **Butuh:** T-007
- **Cakupan:** Backup via `rusqlite::backup` ke file terenkripsi (kunci sama). Restore: salin ke file sementara → `PRAGMA integrity_check` → ganti secara atomik saat restart.
- **AC:** FR-008, DB-AC-06. Backup yang dibuat saat WAL aktif bisa di-restore. File rusak → `RESTORE_INTEGRITY_FAILED` dan DB aktif tidak tersentuh.

### [ ] T-115 Dataset sintetis + uji skala
- **Butuh:** T-105, T-108
- **Cakupan:** `scripts/seed` (binary Rust `atrium-seed`): 50.000 transaksi, 5.000 task (NFR-010). Benchmark summary, list halaman pertama, dan filter.
- **AC:** Hasil P95 dicatat. Summary satu bulan < 100 ms dan list halaman pertama < 50 ms di laptop target (catat jika tidak tercapai, jangan mengubah target). DB-AC-03.

### [ ] T-116 Impor CSV (preview + commit)
- **Butuh:** T-103, T-104
- **Cakupan:** Mapping kolom generik (tanggal, nominal, tipe/tanda, kategori, catatan), preview dengan penanda kemungkinan duplikat (index fingerprint CSV, E-07), commit ke `import_batches`. Fingerprint = SHA-256 dari `date|amountMinor|type|normalized_note`.
- **AC:** FR-020, FR-021, DB-AC-04. Mengimpor file yang sama dua kali → semua baris ditandai duplikat di preview.

### [ ] T-117 Uji offline + gate Phase 1
- **Butuh:** semua T-1xx
- **Cakupan:** Checklist manual + otomatis: putus jaringan, lalu Finance/Tasks/Accounts/Settings tetap berfungsi. Jalankan ulang harness performa (mode tray dan dashboard). Cek AC-008 (grep secret di DB/WAL/log/bundle).
- **AC:** AC-005, NFR-008, `prd.md` §9.1 butir yang relevan. Laporan di `docs/progress.md`.

---

## Phase 2+ (garis besar, dirinci setelah Phase 1 selesai)

- **T-090** Spike rmcp: smoke test `tools/list` + `tools/call` dengan satu tool dummy, lalu kunci versi exact (ADR-010).
- **Phase 2 — Asisten AI:** `atrium-secrets` untuk API key, `atrium-ai` (trait + adapter Anthropic + streaming), provider manager UI, chat UI + indikator konteks, `atrium-tools` registry + permission, usage logging, `atrium-mcp` binary.
- **Phase 3 — Ekosistem:** Google Calendar (OAuth PKCE loopback), GitHub, Sync listener + pairing, Android companion.
