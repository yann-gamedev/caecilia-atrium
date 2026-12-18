# AGENTS.md — Caecilia Atrium

Baca file ini sampai habis sebelum menulis kode apa pun.

## Apa ini

Caecilia Atrium adalah aplikasi desktop pribadi untuk Windows 11 (Tauri 2 + Rust + Svelte 5). Aplikasi ini menyatukan keuangan, tugas, kalender, direktori akun, aktivitas GitHub, pemakaian AI, dan langkah harian dari Android companion. Sifatnya **local-first, single-user, read-only terhadap layanan luar, dan hemat RAM** (target ≤ 100 MiB saat hanya di tray, laptop RAM 8 GB).

## Urutan baca

1. **File ini.**
2. `docs/tasks/T-xxx.md`: file tugas yang diberikan. Baca **hanya** referensi yang disebut di bagian "Baca (hanya ini)" di file itu. Indeks semua tugas ada di `docs/tasks/README.md`.
3. `docs/decisions.md`: keputusan yang mengikat. Jangan mempertanyakan ulang dan jangan mengganti stack.
4. `docs/errata.md`: koreksi terhadap spec v0.1.
5. `docs/structure.md`: lokasi file, lapisan, konvensi, dan perintah.
6. Sesuai jenis tugas:
   - Backend/DB → `contracts/db/migrations/`, `docs/specs/database-design.md`
   - IPC/frontend → `docs/ipc-commands.md`, `docs/design-system.md`
   - AI/MCP (Phase 2) → `contracts/mcp/tools.json`, `docs/specs/api-mcp-spec.md`
   - Android/sync (Phase 3) → `contracts/sync-api/openapi.yaml`
7. `docs/specs/prd.md` dan `srs.md` hanya dirujuk saat perlu konteks requirement (FR-/NFR-/SEC-/AC-).

**Prioritas jika ada konflik:** `contracts/` > `docs/decisions.md` > `docs/errata.md` > `docs/ipc-commands.md` / `docs/design-system.md` > `docs/specs/*`.

## Aturan keras (tidak boleh dilanggar)

1. **Tidak ada SQL di luar `crates/atrium-db/src/repo/`.** Selalu pakai bind parameter. Tidak boleh ada SQL yang dibangun dari input UI, LLM, MCP, atau data eksternal.
2. **Secret tidak pernah masuk ke SQLite, log, file config, URL, pesan error, atau WebView.** Secret hanya lewat `atrium-secrets` (Windows Credential Manager).
3. **Uang = integer minor unit + kode mata uang.** Tidak ada `f32`/`f64`/`number` desimal untuk menghitung uang. Mata uang berbeda tidak dijumlahkan.
4. **Integrasi eksternal read-only.** Tidak ada scope atau endpoint yang menulis ke Google, GitHub, bank, atau sosial media. Tidak ada scraping, cookie browser, atau endpoint privat.
5. **Frontend tidak memanggil `invoke()` di luar `src/lib/api/`.** Tidak memanggil API eksternal. Tidak menyimpan secret.
6. **Command IPC hanya yang ada di `docs/ipc-commands.md`.** Menambah command berarti memperbarui file itu di PR yang sama dan mendaftarkannya di capability.
7. **Migrasi yang sudah di-merge tidak boleh diedit.** Perubahan skema = file migrasi baru + entri di `docs/errata.md` jika mengubah kontrak.
8. **Visual mengikuti `docs/design-system.md`.** Dilarang `backdrop-filter`, gradien, glow, dan hex warna di luar `tokens.css`.
9. **Tidak menambah dependensi besar tanpa alasan.** Setiap dependensi baru dicatat di deskripsi PR beserta alasannya. Library chart, ORM, state manager, dan framework CSS dilarang (ADR-014/015).
10. **Tidak ada proses latar yang boros.** Tidak ada polling < 15 menit, tidak ada busy loop, dan WebView tidak dibuat saat start minimized.
11. **Jika ragu atau spec bertentangan: berhenti, tulis pertanyaan di `docs/progress.md` bagian "Pertanyaan", lalu selesaikan bagian yang tidak ambigu.** Jangan menebak keputusan produk.

## Cara kerja per sesi

1. Ambil **satu** tugas `T-xxx` yang semua dependensinya `[x]`. Ubah statusnya menjadi `[~]`.
2. Baca referensi yang disebut tugas itu.
3. Tulis test lebih dulu untuk aturan bisnis dan validasi (Rust), lalu implementasinya.
4. Jangan menyentuh file di luar cakupan tugas, kecuali perbaikan kecil yang wajib agar build lulus (sebutkan di PR).
5. Tutup dengan Definition of Done di bawah.

## Definition of Done

- [ ] Semua AC tugas lulus, dan cara verifikasinya ditulis di deskripsi PR.
- [ ] `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, dan `cargo test --workspace` lulus.
- [ ] `pnpm -C apps/desktop check`, `lint`, dan `test` lulus (jika menyentuh frontend).
- [ ] Tidak ada `unwrap()`/`expect()` baru di kode non-test, `console.log`, `TODO` tanpa ID tugas, atau kode mati.
- [ ] Teks UI baru ada di `src/lib/i18n/id.ts`.
- [ ] UI baru punya state loading, empty, dan error, serta bisa dipakai dengan keyboard.
- [ ] Status tugas di `docs/tasks/README.md` diubah ke `[x]`, dan satu baris ditambahkan di `docs/progress.md`:
  `| T-xxx | YYYY-MM-DD | ringkasan 1 kalimat | angka ukur jika ada | temuan/pertanyaan |`

## Perintah

```
pnpm install                     # sekali
pnpm dev                         # jalankan app
cargo test --workspace           # test Rust
pnpm -C apps/desktop check       # svelte-check + tsc
pnpm build                       # build installer
```

Daftar lengkapnya ada di `docs/structure.md` §5.

**Ruang disk terbatas.** Baca `docs/build-cache.md` sebelum menghapus `target/` atau menjalankan `cargo clean`. Setelah build, bersihkan `target/` secara selektif sesuai aturan di file itu.

## Glosarium singkat

- **Minor unit:** satuan terkecil mata uang (IDR exponent 0, USD exponent 2).
- **Business date:** tanggal kalender lokal `YYYY-MM-DD` (transaksi, langkah harian). Berbeda dengan instant UTC.
- **Cache eksternal:** salinan data provider (calendar, GitHub). Selalu menampilkan `lastSyncedAt` dan tidak pernah dianggap sumber kebenaran.
- **Module:** fitur yang bisa diaktifkan/nonaktifkan di Settings (`ModuleKey`).
