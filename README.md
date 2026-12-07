# Caecilia Atrium

Pusat kendali pribadi untuk Windows 11: keuangan, tugas, agenda, direktori akun, aktivitas GitHub, pemakaian AI, dan langkah harian dari Android. Semuanya dalam satu aplikasi tray yang ringan dan local-first.

> Status: **pra-implementasi**. Dokumentasi baseline v0.2 sudah siap; kode dimulai dari `T-001` di `docs/tasks/`.

## Stack

Tauri 2 · Rust · Svelte 5 + SvelteKit (static) · SQLite + SQLCipher (rusqlite) · Windows Credential Manager · Android companion (Kotlin, Phase 3)

## Prinsip

- **Local-first:** data milikmu ada di laptop, terenkripsi.
- **Read-only ke luar:** Atrium hanya membaca Google Calendar, GitHub, dan provider lain. Tidak pernah menulis ke sana.
- **AI dengan izin:** asisten hanya memakai tool read-only yang kamu izinkan per domain data.
- **Hemat:** target ≤ 100 MiB RAM saat hanya di tray.

## Dokumentasi

| Untuk | Baca |
|---|---|
| Coding agent | [`AGENTS.md`](AGENTS.md) |
| Keputusan arsitektur | [`docs/decisions.md`](docs/decisions.md) |
| Daftar tugas | [`docs/tasks/README.md`](docs/tasks/README.md) |
| Struktur dan konvensi | [`docs/structure.md`](docs/structure.md) |
| Kontrak IPC | [`docs/ipc-commands.md`](docs/ipc-commands.md) |
| Desain UI | [`docs/design-system.md`](docs/design-system.md) |
| Kontrak data dan API | [`contracts/`](contracts/) |
| Spec baseline (PRD, SRS, DB, API/MCP) | [`docs/specs/`](docs/specs/) + [`docs/errata.md`](docs/errata.md) |

Bagian dari keluarga proyek Caecilia.
