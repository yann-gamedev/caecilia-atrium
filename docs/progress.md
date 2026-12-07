# Progress Log

Satu baris per tugas yang selesai. Tulis apa adanya, termasuk angka yang tidak mencapai target.

| Tugas | Tanggal | Ringkasan | Hasil ukur | Temuan / pertanyaan |
|---|---|---|---|---|
| — | 2026-12-07 | Paket dokumentasi baseline v0.2 dibuat (AGENTS, ADR, errata, kontrak diperbaiki, design system, tasks) | — | — |
| — | 2026-12-07 | Tugas dipecah menjadi 96 tugas mikro (satu file per tugas di docs/tasks/); waktu dipindah dari crate `time` ke `jiff` (perlu tzdb Asia/Jakarta) | — | — |
| T-001 | 2026-12-07 | Cargo workspace (resolver 3, edition 2024) + crate kosong atrium-core/db/secrets dengan dependensi ADR-017 via `workspace = true` | build/test/clippy/fmt lulus; terkunci: serde 1.0.229, thiserror 2.0.21, tracing 0.1.44, uuid 1.29.3, jiff 1.1.0 (rustc 1.100.0) | Cargo 1.100 memberi warning `unused_dependencies` untuk crate kosong; sementara di-`allow` di `[workspace.lints.cargo]` (lihat Temuan). tokio belum terkunci di Cargo.lock karena belum dipakai crate mana pun |

## Temuan

Hal di luar cakupan tugas yang perlu ditangani nanti.

- (T-001) `Cargo.toml` root meng-`allow` lint cargo `unused_dependencies` dan `unused_workspace_dependencies` karena crate masih kosong. Kembalikan ke default (`warn`) setelah T-012, T-013, dan T-019 mengisi crate.
- (T-001) `tokio` hanya dideklarasikan di `[workspace.dependencies]`, jadi belum terkunci di `Cargo.lock`. Versi exact-nya terkunci otomatis saat crate pertama memakainya.

## Pertanyaan

Hal yang membutuhkan keputusan pemilik produk. Agent tidak boleh menebak.
