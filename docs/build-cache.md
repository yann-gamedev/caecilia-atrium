# Cache Build (`target/`) dan Ruang Disk

Baca file ini sebelum menjalankan build Rust, menghapus `target/`, atau mengubah `.gitignore`.

## Konteks

Laptop pengembangan memakai SSD 447 GB yang hampir penuh. Pada 2026-12-09 ruang kosong drive C: tinggal 23 GB, dan `target/` proyek ini sendiri memakan 28,2 GB. Build pertama dari target bersih butuh sekitar **16 menit** karena SQLCipher dan OpenSSL dikompilasi dari sumber (lihat T-013 di `docs/progress.md`). Jadi isi `target/` yang dipakai **jangan** dihapus seluruhnya tanpa alasan.

## Pembersihan 2026-12-09

Pemilik proyek meminta pembersihan selektif. Dependensi hasil kompilasi (OpenSSL, SQLCipher, Tauri, windows-rs) **tidak** dihapus.

| Dihapus | Ukuran | Alasan |
|---|---|---|
| `target/t013-clean-396bdb/` | 4,4 GB | Target terpisah untuk mengukur build bersih T-013. Ukurannya sudah tercatat di `progress.md` |
| `target/debug/incremental/` | 3,4 GB | Cache inkremental (95 sesi), sebagian besar basi. Dibuat ulang otomatis |
| 64 dari 69 folder `target/debug/build/atrium-desktop/<hash>/` | sekitar 10 GB | Keluaran build script `tauri-build` dari varian fitur/flag lama, masing-masing sekitar 1 GB |

Yang dipertahankan: 5 folder `atrium-desktop/<hash>` terbaru (2d7b40bf…, 6c90e77e…, 1134b1c3…, 349aabe1…, 200907af…), seluruh `target/debug/build/<dependensi>/`, `target/debug/deps`, dan `target/release/`.

Total yang dibebaskan: 17,16 GB. Sisa `target/` sekitar 11 GB.

**Dampak ke sesi berikutnya:** build pertama mungkin menjalankan ulang build script `atrium-desktop` dan mengkompilasi ulang crate workspace tanpa cache inkremental. Biasanya selesai dalam beberapa menit. OpenSSL dan SQLCipher **tidak** seharusnya dikompilasi ulang. Jika ternyata dikompilasi ulang, siapkan `OPENSSL_SRC_PERL` (Strawberry Perl portable) seperti di T-013. Laporkan waktu build pertama apa adanya di `progress.md`.

## `target/` tidak lagi di-track Git (2026-12-18)

Sejak `3b4c9b0 Initial commit`, 555 file di bawah `target/` ikut ter-commit walaupun `target/` ada di `.gitignore`. Pemilik proyek menyetujui perbaikannya pada 2026-12-18: PR `chore` menjalankan `git rm -r --cached target`. File lokal tetap ada, dan `.gitignore` kini berlaku penuh. Akibatnya:

- Pembersihan `target/` tidak lagi muncul di `git status` dan tidak menghalangi pindah branch.
- Branch yang dibuat sebelum PR ini masih men-track `target/`. Checkout branch lama bisa menimpa artefak lokal; buat branch baru dari `main`.

## Pembersihan rutin setelah build

Pemilik proyek tidak ingin sisa build menumpuk di disk. Setiap sesi yang menjalankan `cargo build`/`test`/`clippy` ditutup dengan pembersihan **selektif**:

1. Hapus `target/debug/incremental/` (dibuat ulang otomatis).
2. Di `target/debug/build/atrium-*/`, hapus varian `<hash>/` yang tidak dipakai build terakhir (file terbarunya lebih lama dari sesi ini) dan folder varian yang kosong.
3. **Jangan** hapus varian dependensi (OpenSSL, SQLCipher, Tauri, windows-rs, dst.) dan jangan `cargo clean`, kecuali diminta. Kompilasi ulang dependensi itu sekitar 16 menit.
4. Catat ukuran `target/` sebelum dan sesudah di `progress.md` jika pembersihannya berarti.

Pembersihan pertama dengan aturan ini (2026-12-18): `incremental/` 2,0 GB dan 32 varian `atrium-*` yang terakhir dipakai 2026-12-12 (1,6 GB) dihapus. `target/` 11 GB → 7,3 GB. Varian `atrium-desktop` yang dipakai hari ini (tiga di antaranya sekitar 1,2 GB) dipertahankan. `cargo test --workspace` setelahnya selesai dalam 90 detik tanpa kompilasi ulang OpenSSL/SQLCipher.

## Mencegah `target/` membengkak lagi

- Gunakan satu `target/` bersama. Jika butuh target terpisah (misalnya `CARGO_TARGET_DIR` untuk mengukur build bersih), hapus setelah angka ukurnya dicatat, dan sebutkan penghapusannya di `progress.md`.
- Hindari mengganti-ganti fitur atau flag Cargo tanpa perlu, karena setiap kombinasi membuat varian build script sekitar 1 GB.
- Cek ukuran (PowerShell, hanya membaca):
  ```
  robocopy target C:\__x /L /S /NJH /BYTES /NFL /NDL /NC /NP /XJ | Select-String "Bytes"
  ```
- Jika `target/` melebihi sekitar 20 GB, beri tahu pemilik proyek sebelum menghapus apa pun. `cargo-sweep` belum terpasang. Jika pemilik setuju memasangnya (`cargo install cargo-sweep`), `cargo sweep --time 7` menghapus artefak yang tidak dipakai selama 7 hari.
- `cargo clean` penuh hanya dijalankan atas permintaan pemilik proyek, karena build ulangnya sekitar 16 menit.
