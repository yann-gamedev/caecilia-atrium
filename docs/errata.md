# Errata terhadap Baseline v0.1

File ini mencatat bagian `docs/specs/*` yang **sudah tidak berlaku** atau diubah. Jika sebuah spec bertentangan dengan errata, ikuti errata.

| ID | Lokasi di spec | Isi lama | Isi yang berlaku | Dasar |
|---|---|---|---|---|
| E-01 | `srs.md` FR-053 | Tool read-only MVP: Finance, Tasks, Calendar, GitHub, AI Usage | Ditambah **Health** (daily steps) dan **Integrations status**. Health hanya muncul jika modul aktif dan ada perangkat paired | ADR-006 |
| E-02 | `srs.md` §6.1 TokenUsage | `source_type actual/estimated/provider_reported/unavailable`, `estimated_cost` | `usage_source ∈ {provider_actual, provider_reported, local_estimate, unavailable}`, `cost_micros` + `currency_code` | ADR-007 |
| E-03 | `srs.md` §6.1 CalendarEventCache | `unique(provider, external_id)` | `UNIQUE(integration_id, external_calendar_id, external_event_id)` | ADR-008 |
| E-04 | `srs.md` §6.2 | "Gunakan UUID/ULID atau primary key integer" | **UUID v7** string, dibuat di Rust (`uuid::Uuid::now_v7()`), untuk semua PK | DB-ADR-09 |
| E-05 | `prd.md` §6.3 langkah 3 | Contoh tool `finance.get_weekly_summary` | `atrium.finance.get_spending_summary` dengan rentang tanggal mingguan | `contracts/mcp/tools.json` |
| E-06 | `api-mcp-spec.md` §4 | "Nama di atas adalah nama kontrak desain; nama final mengikuti konvensi Tauri" | Nama di `docs/ipc-commands.md` adalah **final** | ADR-009 |
| E-07 | `database-design.md` §6.1, SQL v0.1 | Unique index fingerprint hanya untuk baris yang punya `source_integration_id` (dedupe CSV tidak berjalan) | Provider: unique `(source_integration_id, source_fingerprint)`. CSV: index **non-unique** untuk menandai kemungkinan duplikat saat preview | `contracts/db/migrations/0001_init.sql` |
| E-08 | SQL v0.1 baris 10–14 | PRAGMA di dalam file schema | PRAGMA diset di kode koneksi, bukan di migrasi | `contracts/README.md` |
| E-09 | SQL v0.1 `schema_migrations` | Tanpa kolom checksum | Ada kolom `checksum` (SHA-256), sesuai `database-design.md` §10 | — |
| E-10 | `api-mcp-spec.md` §8.3, §8.6 | Prefix tool `pcc.`, URI `pcc://` | Prefix `atrium.`, URI `atrium://`, server `atrium-personal-data` | ADR-001 |
| E-11 | `srs.md` §2.3 "Frontend: Svelte + TypeScript" | Varian Svelte belum ditentukan | Svelte 5 (runes) + SvelteKit adapter-static | ADR-003 |
| E-12 | `database-design.md` OD-01, `srs.md` OI-02 | Driver dan enkripsi DB terbuka | rusqlite + bundled SQLCipher, kunci di Credential Manager | ADR-004 |
| E-13 | `api-mcp-spec.md` OA-01, OA-04 | SDK MCP dan provider AI pertama terbuka | rmcp; Anthropic | ADR-005, ADR-010 |
| E-14 | `srs.md` FR-023 / §6.1 Task | Field `labels` di Task | Label disimpan lewat tabel `task_labels` + `task_label_links`. DTO memuat `labels: LabelDTO[]` | SQL |
| E-15 | `prd.md` §7 Navigasi | Ada area "Calendar" dan "Tasks" terpisah | Tetap terpisah, tapi Home menampilkan gabungan agenda hari ini. Sidebar mengikuti `docs/design-system.md` §5 | ADR-011 |

## Masih terbuka (belum diputuskan, jangan diasumsikan)

| ID | Isu | Tindakan agent |
|---|---|---|
| O-01 | Spesifikasi CPU/VRAM/storage laptop target (OI-01) | Jangan klaim angka performa. Laporkan hasil ukur apa adanya |
| O-02 | Daftar bank/e-wallet dan format CSV (OI-06) | CSV import di Phase 1 memakai mapping kolom generik, tanpa preset bank |
| O-03 | Versi minimum Android (OI-08) | Di luar Phase 0–1 |
| O-04 | Platform social (OI-07) | Di luar Phase 0–1 |
| O-05 | Reminder lokal saja atau juga push Android (PRD OD-07) | Phase 1: notifikasi native Windows saja |
