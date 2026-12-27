# Struktur Repo dan Konvensi Kode

## 1. Struktur folder

Folder yang ditandai *(Tx)* dibuat oleh tugas tersebut. Jangan membuat folder di luar peta ini tanpa memperbarui file ini di PR yang sama.

```
caecilia-atrium/
├── AGENTS.md                     # wajib dibaca agent paling awal
├── CLAUDE.md                     # pointer ke AGENTS.md
├── README.md
├── Cargo.toml                    # workspace root (T-001)
├── rust-toolchain.toml           # (T-001)
├── package.json                  # pnpm workspace root, script gabungan (T-002)
├── pnpm-workspace.yaml           # (T-002)
├── .editorconfig  .gitignore     # (T-004)
│
├── contracts/                    # SUMBER KEBENARAN: jangan diubah tanpa PR khusus
│   ├── db/migrations/0001_init.sql
│   ├── sync-api/openapi.yaml
│   └── mcp/tools.json
│
├── crates/
│   ├── atrium-core/              # (T-001, isi mulai T-019) domain murni, tanpa Tauri, tanpa rusqlite
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── error.rs          # AppError + ErrorCode
│   │       ├── ids.rs  time.rs  money.rs
│   │       └── <domain>/         # finance/, tasks/, accounts/, settings/
│   │           ├── mod.rs
│   │           ├── dto.rs        # DTO serde camelCase (sama dengan docs/ipc-commands.md)
│   │           ├── validate.rs
│   │           ├── repo.rs       # trait repository (diimplementasikan atrium-db)
│   │           └── service.rs    # business rules, memakai trait repo
│   ├── atrium-db/                # (T-013..T-018) rusqlite + SQLCipher
│   │   └── src/
│   │       ├── connection.rs     # PRAGMA, key, writer thread, reader pool
│   │       ├── migrate.rs        # runner + checksum
│   │       ├── backup.rs
│   │       └── repo/<domain>.rs  # implementasi trait repo (SQL hanya di sini)
│   ├── atrium-secrets/           # (T-012) wrapper keyring / Credential Manager
│   ├── atrium-tools/             # (Phase 2) ToolRegistry + permission
│   ├── atrium-ai/                # (Phase 2) ChatProvider + adapter anthropic
│   └── atrium-mcp/               # (Phase 2) binary stdio rmcp
│
├── apps/
│   ├── desktop/                  # (T-002, T-003) SvelteKit + Tauri
│   │   ├── package.json  vite.config.ts  tsconfig.json   # SvelteKit 3: konfigurasi kit di vite.config.ts (tanpa svelte.config.js)
│   │   ├── static/fonts/         # Inter Variable woff2 (ADR-016)
│   │   ├── src/
│   │   │   ├── app.html  app.css           # import tokens.css
│   │   │   ├── routes/
│   │   │   │   ├── +layout.ts              # export const ssr = false; prerender = true
│   │   │   │   ├── +layout.svelte          # AppShell (sidebar + topbar)
│   │   │   │   ├── +page.svelte            # Home
│   │   │   │   ├── finance/  tasks/  calendar/  developer/
│   │   │   │   ├── ai-usage/  assistant/  devices/  accounts/  settings/
│   │   │   │   ├── dev/ui/                 # galeri komponen, hanya mode dev (T-033)
│   │   │   └── lib/
│   │   │       ├── api/                    # SATU-SATUNYA tempat invoke() dipanggil
│   │   │       │   ├── client.ts           # wrapper invoke + mapping error
│   │   │       │   └── <domain>.ts         # fungsi bertipe per command
│   │   │       ├── types/                  # tipe TS DTO (cermin dto.rs)
│   │   │       ├── components/
│   │   │       │   ├── ui/                 # primitif: Button, Card, Input, Select, Badge, Dialog, ...
│   │   │       │   ├── charts/             # SVG: AreaChart, BarChart, ProgressRing
│   │   │       │   └── <domain>/           # komponen spesifik modul
│   │   │       ├── dev/                    # isi galeri /dev/ui, tidak ikut ke build produksi
│   │   │       ├── design/tokens.css       # token dari docs/design-system.md
│   │   │       ├── stores/                 # state Svelte 5 (.svelte.ts, runes)
│   │   │       ├── format/                 # formatMoney, formatDate (Asia/Jakarta default)
│   │   │       └── i18n/id.ts              # semua teks UI
│   │   └── src-tauri/
│   │       ├── Cargo.toml  tauri.conf.json  build.rs
│   │       ├── capabilities/main-window.json   # allowlist command
│   │       ├── icons/
│   │       └── src/
│   │           ├── main.rs  lib.rs         # builder, plugin, state
│   │           ├── tray.rs  lifecycle.rs
│   │           └── commands/<domain>.rs    # command tipis: parse → service → DTO
│   └── android/                  # (Phase 3) Kotlin companion; kosong sampai saat itu
│
├── scripts/
│   ├── perf/measure-process-group.ps1      # (T-028) RAM/CPU process group
│   └── seed/                               # (T-180) generator dataset sintetis
│
└── docs/
    ├── decisions.md  errata.md  structure.md
    ├── ipc-commands.md  design-system.md
    ├── tasks/  README.md (indeks) + T-xxx.md (satu file per tugas)
    ├── progress.md                         # log singkat per tugas (agent menambah 1 baris)
    └── specs/  prd.md  srs.md  database-design.md  api-mcp-spec.md
```

## 2. Aturan lapisan (dependency rule)

```
Svelte component → lib/api/<domain>.ts → invoke() → src-tauri/commands → atrium-core service → trait repo ← atrium-db
```

- Komponen Svelte **tidak** memanggil `invoke()` langsung. Selalu lewat `lib/api`.
- `atrium-core` **tidak** bergantung pada `tauri`, `rusqlite`, atau `keyring`.
- `src-tauri/commands` **tidak** berisi SQL dan tidak berisi business rule. Tugasnya hanya validasi bentuk, memanggil service, lalu memetakan error.
- SQL hanya ada di `crates/atrium-db/src/repo/`.
- Secret hanya dibaca di `atrium-secrets` dan tidak pernah dikembalikan ke frontend.

## 3. Konvensi Rust

- Edition 2024. `cargo fmt` dan `cargo clippy --workspace --all-targets -- -D warnings` harus bersih.
- Error: `thiserror` di library. Tidak ada `unwrap()`/`expect()` di kode non-test, kecuali saat startup dengan pesan yang jelas.
- Uang: tipe `MinorAmount(i64)` + `CurrencyCode`. Tidak ada `f32`/`f64` untuk uang, di mana pun.
- Waktu: crate `jiff` (butuh database timezone IANA untuk Asia/Jakarta; aktifkan feature `tzdb-bundle-always` agar konsisten di Windows). Instant disimpan sebagai RFC 3339 UTC; tanggal bisnis sebagai `jiff::civil::Date` → `YYYY-MM-DD`.
- ID: `uuid::Uuid::now_v7()`, disimpan sebagai string lowercase berstrip.
- Logging: `tracing` dengan field terstruktur. Dilarang me-log isi `note`, `description`, prompt, token, atau payload Health.
- Test: unit test di file yang sama (`#[cfg(test)]`). Test integrasi repo memakai DB SQLCipher sementara di `tempdir` dengan kunci test.

## 4. Konvensi TypeScript / Svelte

- Svelte 5 runes (`$state`, `$derived`, `$props`). Tidak memakai store lama `writable` kecuali dibutuhkan library.
- `tsconfig` strict + `noUncheckedIndexedAccess`.
- Nama file komponen `PascalCase.svelte`; nama file lain `kebab-case.ts`.
- Format uang dan tanggal hanya lewat `lib/format`. Default timezone `Asia/Jakarta`, locale `id-ID`.
- Styling: CSS biasa per komponen (`<style>`) yang memakai variabel dari `tokens.css`. Tidak ada Tailwind. Tidak ada nilai warna hardcode di komponen.
- Lint: `pnpm -C apps/desktop check` (svelte-check) dan `pnpm -C apps/desktop lint` harus lulus.

## 5. Perintah standar

Dibuat di T-001 sampai T-004. Agent wajib menjalankan semuanya sebelum menyatakan tugas selesai.

| Tujuan | Perintah |
|---|---|
| Install | `pnpm install` |
| Dev app | `pnpm dev` (alias `pnpm -C apps/desktop tauri dev`) |
| Test Rust | `cargo test --workspace` |
| Lint Rust | `cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings` |
| Cek frontend | `pnpm -C apps/desktop check && pnpm -C apps/desktop lint` |
| Test frontend | `pnpm -C apps/desktop test` (Vitest, untuk `lib/format` dan `lib/api`) |
| Build | `pnpm build` (alias `tauri build`) |
| Ukur performa | `pwsh scripts/perf/measure-process-group.ps1 -Mode tray -Minutes 10` |

## 6. Git

- Branch: `t-<id>-<slug>`, contoh `t-103-transactions-service`.
- Commit: Conventional Commits dalam bahasa Inggris, contoh `feat(finance): add transaction create service`.
- Satu PR = satu ID tugas. Judul PR: `T-103: Transactions service`.
