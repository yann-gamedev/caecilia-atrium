# Progress Log

Satu baris per tugas yang selesai. Tulis apa adanya, termasuk angka yang tidak mencapai target.

| Tugas | Tanggal | Ringkasan | Hasil ukur | Temuan / pertanyaan |
|---|---|---|---|---|
| — | 2026-12-07 | Paket dokumentasi baseline v0.2 dibuat (AGENTS, ADR, errata, kontrak diperbaiki, design system, tasks) | — | — |
| — | 2026-12-07 | Tugas dipecah menjadi 96 tugas mikro (satu file per tugas di docs/tasks/); waktu dipindah dari crate `time` ke `jiff` (perlu tzdb Asia/Jakarta) | — | — |
| T-001 | 2026-12-07 | Cargo workspace (resolver 3, edition 2024) + crate kosong atrium-core/db/secrets dengan dependensi ADR-017 via `workspace = true` | build/test/clippy/fmt lulus; terkunci: serde 1.0.229, thiserror 2.0.21, tracing 0.1.44, uuid 1.29.3, jiff 1.1.0 (rustc 1.100.0) | Cargo 1.100 memberi warning `unused_dependencies` untuk crate kosong; sementara di-`allow` di `[workspace.lints.cargo]` (lihat Temuan). tokio belum terkunci di Cargo.lock karena belum dipakai crate mana pun |
| T-002 | 2026-12-07 | Scaffold SvelteKit 3 + Svelte 5 + TS strict di apps/desktop dengan adapter-static (fallback index.html), ssr=false, prerender=true; script root dev/build/check | build menghasilkan `build/` statis; svelte-check 0 error 0 warning; terkunci: svelte 5.60.2, kit 3.5.0, adapter-static 4.0.1, vite 8.4.1, vite-plugin-svelte 7.3.3, svelte-check 4.7.9, typescript 6.0.3 | TypeScript memakai 6.0.3, bukan 7.0.x (ADR-017); `svelte.config.js` tidak dipakai di SvelteKit 3. Lihat Temuan & Pertanyaan |
| T-003 | 2026-12-07 | Integrasi Tauri 2: crate `apps/desktop/src-tauri` (atrium-desktop) jadi member workspace, satu window `main`, ikon placeholder, `pnpm dev`/`pnpm build` = `tauri dev`/`tauri build` | `pnpm dev` membuka window "Caecilia Atrium" (luar 1296×839 termasuk bingkai) yang menampilkan halaman SvelteKit; build/clippy/fmt/test Rust dan svelte-check lulus; terkunci: tauri 2.13.0, tauri-build 2.8.0, @tauri-apps/cli 2.13.0 | `tauri-build` bernomor versi sendiri (2.8 untuk tauri 2.13). Ikon masih placeholder. Lihat Temuan |
| T-004 | 2026-12-07 | Tooling frontend: ESLint (flat config + svelte + typescript-eslint, `no-console`), Prettier + plugin svelte, Vitest dengan test sanity; script `check`/`lint`/`format`/`test`; `.editorconfig` dan `.gitignore` | Semua perintah §5 (kecuali perf) lulus: install, `pnpm dev` (window muncul), test Rust, lint Rust, check+lint frontend, Vitest 1/1, `pnpm build` → MSI 2,86 MiB + NSIS 1,89 MiB (release 3m10s); terkunci: eslint 10.16.0, typescript-eslint 8.74.0, eslint-plugin-svelte 3.24.1, prettier 3.10.2, prettier-plugin-svelte 4.2.0, vitest 5.1.2 | `tauri build` pertama mengunduh WiX 3.14 dan NSIS 3.13 dari GitHub. Lihat Temuan |
| T-005 | 2026-12-07 | GitHub Actions menjalankan pemeriksaan Rust dan frontend di Windows untuk push dan PR ke `main`, dengan cache Cargo dan pnpm | [CI Windows lulus di PR #1](https://github.com/yann-gamedev/caecilia-atrium/actions/runs/47852293101) | Checkout mempertahankan LF agar Prettier lulus |
| T-006 | 2026-12-07 | Plugin single-instance Tauri memulihkan dan memfokuskan jendela `main` saat aplikasi dijalankan lagi | Dua kali menjalankan executable release menyisakan 1 proses. Proses kedua keluar dengan kode 0 dan jendela pertama kembali mendapat fokus | Plugin terkunci di 2.5.5. Format, Clippy, dan test Rust lulus |
| T-007 | 2026-12-07 | Ikon tray Windows menyediakan aksi dashboard, pengaturan, dan keluar | Menu native berisi 5 entri, Sinkronkan Sekarang nonaktif, dan Keluar berakhir dengan kode 0 | Gemini mengimplementasikan tray. Codex memperbaiki aktivasi single-instance saat startup dan memverifikasi 4 peluncuran ulang cepat |
| T-008 | 2026-12-08 | Menutup jendela utama menyembunyikan dashboard ke tray. Menu Keluar tetap mengakhiri aplikasi | Uji release Windows lulus. Ikon tray dan proses bertahan saat jendela ditutup. Keluar menghentikan aplikasi dan 6 proses WebView2 miliknya | Gemini mengimplementasikan lifecycle dan 3 unit test. Codex meninjau kode dan memverifikasi perilaku Windows |
| T-009 | 2026-12-08 | Startup `--minimized` hanya mengaktifkan tray dan menunda WebView2 sampai dashboard diminta | Uji release mencatat 0 proses WebView2 milik aplikasi selama 3 detik sebelum aktivasi. Startup biasa, klik tray, dan peluncuran kedua membuka dashboard | Gemini mengimplementasikan fitur. Codex memperbaiki regresi tutup-ke-tray pada window yang dibuat saat runtime. 11 unit test lulus |
| T-010 | 2026-12-08 | Tracing menulis log JSON harian ke `%LOCALAPPDATA%/CaeciliaAtrium/logs` dengan level yang dapat diatur | Uji Windows mempertahankan 7 file, mencatat 0 byte stdout dan stderr pada release, serta memverifikasi stderr debug dan `ATRIUM_LOG=warn` | Codex mengambil alih karena kuota Gemini. Format, Clippy, dan 13 unit test lulus |

## Temuan

Hal di luar cakupan tugas yang perlu ditangani nanti.

- (T-001) `Cargo.toml` root meng-`allow` lint cargo `unused_dependencies` dan `unused_workspace_dependencies` karena crate masih kosong. Kembalikan ke default (`warn`) setelah T-012, T-013, dan T-019 mengisi crate.
- (T-001) `tokio` hanya dideklarasikan di `[workspace.dependencies]`, jadi belum terkunci di `Cargo.lock`. Versi exact-nya terkunci otomatis saat crate pertama memakainya.
- (T-002) SvelteKit 3 menolak `svelte.config.js` (error `config_file_unsupported`). Konfigurasi kit (adapter) dipindah ke `sveltekit({...})` di `apps/desktop/vite.config.ts`, dan `tsconfig.json` meng-extend `$app/tsconfig`. `docs/structure.md` §1 sudah diperbarui.
- (T-002) `vite build` memberi warning `adapter_fallback_overwrites`: karena `prerender = true`, `build/index.html` hasil prerender ditimpa oleh fallback `index.html`. Dengan `ssr = false` isi keduanya sama-sama shell kosong, jadi aman, tetapi warning tetap muncul.
- (T-003) `tauri-build` tidak mengikuti nomor versi `tauri`: pasangan tauri 2.13 adalah tauri-build 2.8. Di `Cargo.toml` root dideklarasikan `tauri-build = "2.8"`. ADR-017 tidak mencantumkan tauri-build; pertimbangkan menambahkannya.
- (T-003) Ikon aplikasi di `apps/desktop/src-tauri/icons/` adalah placeholder (huruf "A" di kotak gelap) yang dibuat dengan `tauri icon`. Ikon Android/iOS dihapus karena aplikasi hanya untuk Windows. Ganti dengan ikon final sebelum rilis.
- (T-003) `tauri.conf.json` belum mengatur `app.security.csp` (default Tauri: tanpa CSP). Belum ada tugas yang saya baca yang mengaturnya; perlu ditetapkan sebelum ada data nyata di WebView.
- (T-004) `pnpm build` membuat dua installer (MSI dan NSIS) karena `bundle.targets = "all"`. Pada build pertama, Tauri mengunduh WiX dan NSIS dari GitHub, sehingga CI (T-005) butuh akses jaringan atau cache. Tetapkan target installer yang dipakai saat menyusun rilis.
- (T-004) Konfigurasi Vitest meng-extend `vite.config.ts` (lewat `mergeConfig`) agar alias `$lib` tersedia untuk test `lib/format` dan `lib/api`.

## Pertanyaan

Hal yang membutuhkan keputusan pemilik produk. Agent tidak boleh menebak.

- (T-002) **Versi TypeScript.** ADR-017 menetapkan TypeScript 7.0.x, tetapi `@sveltejs/kit` 3.5.0 meminta `^6.0.0 || ^7.1.0` dan `svelte-check` 4.7.9 meminta `^5.0.0 || ^6.0.0`. Versi 7.1 belum dirilis. Sementara dipakai 6.0.3 (memenuhi kedua peer). Setuju ADR-017 diperbarui ke 6.0.x sampai svelte-check mendukung 7.x?
  - **Terjawab (2026-12-07):** Ya. ADR-017 diubah ke TypeScript 6.0.x. TypeScript tetap 6.0.x sampai svelte-check mendukung 7.x; upgrade lewat PR khusus.
- (T-002) **`prerender`.** ADR-003 menulis "`prerender = false` kecuali root", sedangkan T-002 dan `docs/structure.md` meminta `export const prerender = true` di `+layout.ts` (berlaku untuk semua route). Yang diimplementasikan mengikuti T-002. Perlu ditegaskan mana yang benar; jika ADR-003, ubah `+layout.ts` ke `prerender = false` dan tambah `export const prerender = true` di `+page.ts` root.
  - **Terjawab (2026-12-07):** Ikuti T-002. ADR-003 diubah menjadi `ssr = false` dan `prerender = true` di root `+layout.ts`, dengan konfigurasi adapter di `vite.config.ts` karena SvelteKit 3 tidak memakai `svelte.config.js`. Kode tidak perlu diubah.
