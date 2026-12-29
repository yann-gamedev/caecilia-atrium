# Ukur performa

`measure-process-group.ps1` mengukur RAM dan CPU aplikasi beserta semua proses turunannya, termasuk WebView2. Hasilnya dibandingkan dengan target NFR-001, NFR-002, dan NFR-004 di `docs/specs/srs.md`.

Butuh PowerShell 7 dan aplikasi yang sudah berjalan. Pakai build release, karena build debug memakai lebih banyak RAM.

```powershell
# Mode tray: jalankan aplikasi dengan --minimized, tunggu 5 menit, lalu:
pwsh scripts/perf/measure-process-group.ps1 -Mode tray -Minutes 10

# Mode dashboard: buka dashboard, tunggu sampai idle, lalu:
pwsh scripts/perf/measure-process-group.ps1 -Mode dashboard -Minutes 10
```

| Parameter | Isi |
|---|---|
| `-Mode` | `tray` atau `dashboard`; menentukan target RAM |
| `-Minutes` | Lama pengukuran, default 10 |
| `-Exe` | Nama proses utama tanpa `.exe`, default `caecilia-atrium` |
| `-OutFile` | Lokasi CSV, default `target/perf/` |

Sampel diambil tiap 5 detik. RAM adalah jumlah working set semua proses, jadi memori yang dipakai bersama terhitung lebih dari sekali. CPU adalah persen dari seluruh core.
