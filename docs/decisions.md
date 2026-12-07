# Keputusan Arsitektur (ADR)

Setiap keputusan di sini **mengikat**. Jika `docs/specs/*` masih menyebut sesuatu sebagai "kandidat", "konseptual", atau "keputusan terbuka", jawabannya ada di sini. Untuk mengubah keputusan, tambahkan ADR baru yang menggantikan ADR lama (status lama menjadi `Superseded by ADR-xxx`). ADR lama tidak dihapus.

Format: **Keputusan**, lalu **Alasan**, lalu **Konsekuensi untuk kode**.

---

## ADR-001 — Nama produk dan prefix

- **Keputusan:** Produk bernama **Caecilia Atrium**. Repo `caecilia-atrium`. Prefix kode `atrium` (crate `atrium-*`, tool MCP `atrium.*`, URI resource `atrium://`, folder data `%APPDATA%\CaeciliaAtrium\`). Bundle identifier Tauri: `dev.yanndev.caecilia.atrium`.
- **Alasan:** Satu keluarga dengan `caecilia-engineering` dan `caecilia-security`.
- **Konsekuensi:** "PCC" di `docs/specs/*` dibaca sebagai Atrium. Kode baru tidak boleh memakai nama `pcc`.

## ADR-002 — Monorepo

- **Keputusan:** Satu repo berisi desktop, Android, kontrak, dan dokumentasi. Struktur lengkap ada di `docs/structure.md`.
- **Alasan:** Kontrak (SQL, OpenAPI, MCP) dipakai bersama oleh desktop dan Android, dan agent perlu melihat semuanya dalam satu konteks.
- **Konsekuensi:** Cargo workspace ada di root. `apps/android` baru diisi di Phase 3.

## ADR-003 — Stack desktop

- **Keputusan:** Tauri 2 + Rust (edition 2024) + Svelte 5 + SvelteKit dengan `adapter-static` (SPA: `ssr = false` dan `prerender = true` di root `+layout.ts`; konfigurasi adapter ada di `vite.config.ts` karena SvelteKit 3 tidak memakai `svelte.config.js`). TypeScript strict.
- **Alasan:** Sesuai baseline PRD/SRS. SvelteKit memberi routing bawaan. adapter-static menghasilkan aset statis yang dibungkus Tauri tanpa server Node.
- **Konsekuensi:** Tidak boleh ada `+page.server.ts`, `+server.ts`, atau form actions. Semua data lewat Tauri IPC.

## ADR-004 — Driver database dan enkripsi

- **Keputusan:** `rusqlite` dengan feature `bundled-sqlcipher-vendored-openssl`, plus `backup`. Satu **writer thread** (antrian perintah lewat channel) dan pool **maksimal 2 reader**. Kunci DB berupa 32 byte random (CSPRNG), disimpan di Windows Credential Manager via crate `keyring` (service `CaeciliaAtrium`, user `db-key`).
- **Alasan:** rusqlite punya build SQLCipher bawaan, sehingga paling sedikit masalah linking di Windows. Query sinkron sederhana dan cocok dengan model single writer di DB-ADR-08.
- **Konsekuensi:**
  - Tidak ada sqlx dan tidak ada ORM.
  - Semua SQL hidup di modul `repo` di `crates/atrium-db`, dengan bind parameter.
  - Command Tauri yang menyentuh DB menjalankan pekerjaannya lewat `tokio::task::spawn_blocking` atau mengirim ke writer thread. UI thread tidak boleh terblokir.
  - Jika SQLCipher gagal di-build pada T-013, **berhenti dan laporkan**. Jangan diam-diam pindah ke SQLite tanpa enkripsi.

## ADR-005 — Provider AI pertama

- **Keputusan:** Adapter pertama untuk **Anthropic Messages API** dengan streaming SSE. Usage diambil dari event `message_start` dan `message_delta` dengan `usage_source = provider_actual`.
- **Alasan:** Pilihan pemilik produk (OA-04).
- **Konsekuensi:** Trait `ChatProvider` tetap provider-neutral. Tidak ada tipe khusus Anthropic yang bocor ke domain atau UI. Adapter kedua (bebas pilih) wajib lolos conformance test yang sama.

## ADR-006 — Health masuk katalog MCP MVP

- **Keputusan:** `atrium.health.get_daily_steps` termasuk tool read-only MVP. Tool ini **tidak muncul di `tools/list`** jika modul Health nonaktif atau tidak ada perangkat paired yang aktif.
- **Alasan:** Menyelaraskan SRS FR-053 dengan API spec.
- **Konsekuensi:** FR-053 direvisi (lihat `docs/errata.md` E-01). Tool baru bisa diuji end-to-end setelah Phase 3, tapi registry dan permission sudah ada sejak Phase 2.

## ADR-007 — Enum sumber token usage

- **Keputusan:** `usage_source ∈ {provider_actual, provider_reported, local_estimate, unavailable}`. Nilai token yang tidak diketahui disimpan `NULL`, bukan `0`.
- **Konsekuensi:** Field `source_type` di SRS §6.1 diganti (E-02). DTO dan UI memakai empat nilai yang sama. UI menampilkan label: Aktual, Dilaporkan provider, Estimasi, Tidak tersedia.

## ADR-008 — Unique key cache Calendar

- **Keputusan:** `UNIQUE(integration_id, external_calendar_id, external_event_id)`, sesuai SQL.
- **Konsekuensi:** SRS §6.1 `unique(provider, external_id)` tidak berlaku (E-03).

## ADR-009 — Penamaan IPC command

- **Keputusan:** Tauri command memakai `snake_case` dengan pola `<domain>_<action>`. Daftar final ada di `docs/ipc-commands.md`. Semua field DTO dikirim dalam `camelCase` (`#[serde(rename_all = "camelCase")]`).
- **Konsekuensi:** Command yang tidak ada di `docs/ipc-commands.md` tidak boleh dibuat tanpa memperbarui file itu di PR yang sama. Setiap command didaftarkan di capability `main-window` (allowlist).

## ADR-010 — SDK MCP

- **Keputusan:** Crate `rmcp` (SDK Rust resmi), transport stdio. Versi dikunci exact (`=x.y.z`) setelah smoke test `tools/list` + `tools/call` lulus (T-090). Server MCP adalah binary terpisah `atrium-mcp` yang dijalankan on-demand.
- **Konsekuensi:** Chat internal Atrium **tidak** memakai MCP. Chat internal memanggil `ToolRegistry` in-process dari `crates/atrium-tools`. MCP server memakai registry yang sama. Log server MCP hanya ke stderr.

## ADR-011 — Gaya visual

- **Keputusan:** Apple-style minimal, permukaan **solid**, mode terang dan gelap. Spesifikasi lengkap di `docs/design-system.md`.
- **Konsekuensi:** Dilarang: `backdrop-filter`, glassmorphism, background glow, kartu bergradien, gradien teks. Animasi maksimal 200 ms dan menghormati `prefers-reduced-motion`.

## ADR-012 — Granularitas tugas agent

- **Keputusan:** 1 tugas = 1 PR kecil, berisi acceptance criteria yang bisa diuji. Satu file per tugas di `docs/tasks/`, indeks di `docs/tasks/README.md`.
- **Konsekuensi:** Agent mengerjakan satu ID tugas per sesi, tidak merembet ke tugas berikutnya, dan menutup sesi dengan checklist "Definition of Done" dari `AGENTS.md`.

## ADR-013 — Bahasa dokumentasi

- **Keputusan:** Dokumentasi dalam Bahasa Indonesia. **Identifier kode, nama tabel, error code, dan pesan commit dalam bahasa Inggris.** Teks UI dalam Bahasa Indonesia, dikumpulkan di `apps/desktop/src/lib/i18n/id.ts` (tidak di-hardcode di komponen).

## ADR-014 — Struktur crate Rust

- **Keputusan:** Logika domain tidak bergantung pada Tauri. Pembagiannya:
  - `atrium-core`: tipe domain, DTO, validasi, error, dan service yang memakai trait repo.
  - `atrium-db`: koneksi, migrasi, implementasi repo, dan backup.
  - `atrium-secrets`: wrapper Credential Manager.
  - `atrium-tools`: ToolRegistry dan permission (Phase 2).
  - `atrium-ai`: provider adapter (Phase 2).
  - `atrium-mcp`: binary stdio (Phase 2).
  - `apps/desktop/src-tauri`: command tipis, tray, dan lifecycle.
- **Alasan:** Service bisa diuji dengan `cargo test` tanpa membuka window. Ini memenuhi NFR-012/013.

## ADR-015 — Chart dan ikon

- **Keputusan:** Chart di Phase 1 dibuat sendiri sebagai komponen SVG kecil (line/area, bar, progress ring). Tidak ada library chart. Ikon memakai `@lucide/svelte` dengan import per ikon.
- **Alasan:** Menjaga RAM dan ukuran bundle (NFR-002). Chart yang dibutuhkan masih sederhana.

## ADR-016 — Font

- **Keputusan:** Inter Variable (woff2) dibundel lokal di `apps/desktop/static/fonts/`, dengan fallback `"Segoe UI Variable", system-ui`. Angka memakai `font-variant-numeric: tabular-nums`. Tidak ada font dari CDN, karena aplikasi harus berjalan offline.

## ADR-017 — Versi dependensi

- **Keputusan:** Versi berikut adalah baseline per 7 Desember 2026 (dicek dari npm dan crates.io). T-001 (Cargo) dan T-002 (pnpm) mengunci versi exact di `Cargo.lock` dan `pnpm-lock.yaml`. Upgrade major hanya lewat PR khusus.

| Paket | Versi baseline |
|---|---|
| tauri / @tauri-apps/cli / @tauri-apps/api | 2.13.x |
| tauri-plugin-autostart / notification / single-instance | 2.7 / 2.8 / 2.5 |
| svelte | 5.60.x |
| @sveltejs/kit / adapter-static | 3.5.x / 4.0.x |
| vite / typescript | 8.4.x / 6.0.x |
| @lucide/svelte | 1.88.x |
| rusqlite | 0.43.x |
| keyring | 4.2.x |
| rmcp | 3.12.x (dikunci exact di T-090) |
| tokio / serde / thiserror / tracing / uuid / jiff | 1.54 / 1.0 / 2.0 / 0.1 / 1.29 / 1.1 |
| tauri-plugin-dialog / csv / sha2 | 2.9 / 1.4 / 0.11 |

TypeScript tetap 6.0.x sampai svelte-check mendukung 7.x (SvelteKit 3.5 sudah menerima ^7.1). Upgrade lewat PR khusus.

- **Package manager:** pnpm untuk frontend dan cargo untuk Rust. Toolchain Rust stable dikunci lewat `rust-toolchain.toml`.
