# contracts/

Isi folder ini adalah **sumber kebenaran** untuk bentuk data dan antarmuka. Jika kode, dokumen spec, atau asumsi agent berbeda dengan file di sini, file di sini yang benar. Perubahan kontrak harus lewat PR tersendiri, lalu `docs/errata.md` diperbarui.

| File | Isi | Dipakai oleh |
|---|---|---|
| `db/migrations/0001_init.sql` | DDL 33 tabel, constraint, index, seed mata uang | `crates/atrium-db` (di-embed lewat `include_str!`) |
| `sync-api/openapi.yaml` | OpenAPI 3.1 untuk Android Sync API (`/api/v1`) | Listener sync desktop (Phase 3) dan `apps/android` |
| `mcp/tools.json` | Katalog desain tool MCP + policy (BUKAN payload `tools/list`) | `crates/atrium-tools` (registry) dan `crates/atrium-mcp` |
| IPC command | Didefinisikan di `docs/ipc-commands.md` | `apps/desktop/src-tauri` dan `apps/desktop/src/lib/api` |

## Aturan migrasi

- Nama file: `NNNN_deskripsi_snake_case.sql`, nomor naik terus, tidak boleh dilompati.
- Migrasi yang sudah di-merge ke `main` **tidak boleh diedit**. Perubahan berikutnya = file migrasi baru.
- Runner menyimpan checksum SHA-256 setiap file di `schema_migrations.checksum`. Jika checksum file yang sudah diterapkan berubah, aplikasi menolak start dengan error `MIGRATION_CHECKSUM_MISMATCH`.
- File migrasi tidak berisi `PRAGMA`. Semua PRAGMA ada di kode koneksi.
- Setiap migrasi berjalan dalam satu transaksi. Sebelum migrasi yang destructive, runner membuat backup terenkripsi lebih dulu.

## Perubahan dari baseline v0.1

Lihat `docs/errata.md`: E-07 (index fingerprint CSV), E-08 (PRAGMA keluar dari migrasi), E-09 (kolom `checksum`), dan E-10 (prefix `atrium.` untuk nama tool MCP).
