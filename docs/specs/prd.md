> **Baseline v0.1 (23 Nov 2026), hasil konversi dari PCC_Dokumentasi_v0.1.docx.** Nama produk sekarang **Caecilia Atrium** (dulu "Personal Command Center / PCC"). Jika isi file ini bertentangan dengan `docs/decisions.md` atau `docs/errata.md`, ikuti kedua file itu.

# Bagian I — Product Requirement Document (PRD)

*Visi produk, ruang lingkup, kebutuhan pengguna, prioritas, dan roadmap.*

|                              |                                                              |
|------------------------------|--------------------------------------------------------------|
| **Versi dokumen**            | 0.1                                                          |
| **Status**                   | Draf baseline untuk validasi                                 |
| **Tanggal**                  | 23 November 2026                                             |
| **Platform target**          | Windows 11 (desktop) + Android (companion)                   |
| **Profil perangkat desktop** | RAM 8 GB, NVIDIA RTX 3050; CPU/VRAM/storage belum ditentukan |
| **Model deployment**         | Hybrid; local-first dengan integrasi cloud terpilih          |
| **Pemilik produk**           | Pengguna / Product Owner                                     |

> **Catatan:** Dokumen ini merupakan baseline awal. Nilai target performa dan dukungan integrasi wajib diverifikasi melalui prototype serta dokumentasi resmi provider sebelum rilis produksi.

## 1. Ringkasan Produk

Personal Command Center (PCC) adalah aplikasi desktop pribadi untuk Windows 11 yang menyatukan pengelolaan keuangan, tugas, kalender, akun digital, aktivitas developer, pemantauan penggunaan AI, dan ringkasan data smartphone. Aplikasi dirancang local-first: data yang dibuat langsung oleh pengguna disimpan pada laptop, sedangkan layanan eksternal dihubungkan melalui API resmi dan sinkronisasi yang dapat dikontrol.

PCC juga menyediakan antarmuka chatbot AI yang dapat memakai provider/model melalui API key milik pengguna. Dukungan akun subscription hanya akan diimplementasikan apabila provider menyediakan mekanisme integrasi eksternal yang resmi dan diizinkan; langganan aplikasi konsumen tidak diasumsikan setara dengan akses API.

> **Ringkasan keputusan produk:** Windows 11 + Android; hybrid local-first; RAM 8 GB sebagai batas perangkat; Tauri 2 + Rust + Svelte sebagai kandidat stack; SQLite sebagai database lokal; AI chat dan penghematan resource menjadi perhatian utama.

### 1.1 Masalah yang ingin diselesaikan

- Informasi pribadi tersebar di banyak aplikasi dan layanan, sehingga pengguna harus berpindah-pindah untuk mengetahui kondisi aktivitasnya.

- Pencatatan transaksi, pengeluaran mingguan/bulanan, dan tugas memerlukan tempat yang konsisten.

- Penggunaan layanan developer dan AI perlu diringkas dalam satu overview, termasuk aktivitas GitHub serta pemakaian token apabila data tersedia.

- Data dasar dari smartphone, terutama jumlah langkah harian, diharapkan dapat ditampilkan bersama ringkasan aktivitas desktop.

- Aplikasi harus selalu siap ketika laptop menyala, tetapi tidak boleh menjadi beban RAM/CPU yang berarti.

### 1.2 Pernyataan produk

Untuk satu pengguna yang ingin mengelola aktivitas personal dan digitalnya, PCC menyediakan pusat kendali desktop yang ringan, modular, aman, dan dapat diperluas. Berbeda dari kumpulan aplikasi terpisah, PCC menggabungkan data lokal dan ringkasan integrasi eksternal dalam satu interface dengan AI sebagai lapisan bantuan, bukan sebagai pemilik data atau pengendali tanpa izin.

## 2. Visi, Sasaran, dan Prinsip Produk

### 2.1 Visi

Menjadi pusat kendali pribadi yang membantu pengguna memahami dan mengelola aktivitas sehari-hari melalui dashboard terpadu dan AI assistant, dengan kontrol data tetap berada di tangan pengguna.

### 2.2 Sasaran produk

| **ID** | **Sasaran**                                          | **Indikator hasil**                                                                          |
|--------|------------------------------------------------------|----------------------------------------------------------------------------------------------|
| G-01   | Mengonsolidasikan pencatatan keuangan dan budgeting. | Transaksi dapat dicatat, dikategorikan, dan diringkas per minggu/bulan.                      |
| G-02   | Mengelola tugas serta agenda.                        | Tugas, deadline, pengingat lokal, dan agenda kalender terlihat dari satu aplikasi.           |
| G-03   | Menyediakan overview ekosistem developer dan AI.     | Ringkasan GitHub dan penggunaan AI ditampilkan ketika API/provider memberi data.             |
| G-04   | Menyediakan interface AI terpadu.                    | Pengguna dapat memilih provider dan bertanya atas data yang secara eksplisit diizinkan.      |
| G-05   | Menghubungkan smartphone Android secara terbatas.    | Ringkasan langkah harian tersinkron tanpa meminta izin data yang tidak relevan.              |
| G-06   | Meminimalkan konsumsi sumber daya.                   | Aplikasi tray idle menggunakan RAM/CPU rendah dan modul berat hanya aktif on-demand.         |
| G-07   | Menjaga privasi dan kendali.                         | Integrasi read-only secara default, kredensial terlindungi, dan data dapat diekspor/dihapus. |

### 2.3 Prinsip produk

- Local-first: database lokal menjadi sumber utama untuk data yang dibuat dan dikelola PCC.

- Read-only by default: integrasi eksternal tidak boleh menulis atau mengubah akun sumber pada baseline awal.

- On-demand: UI, MCP, sinkronisasi, dan proses analitik tidak berjalan terus-menerus tanpa kebutuhan.

- Least privilege: minta scope/API permission paling sempit yang cukup untuk fitur yang diaktifkan.

- Provider-neutral: AI provider dapat ditambah atau diganti tanpa mengubah modul domain.

- Transparent AI: sebelum data dikirim ke provider LLM, aplikasi menjelaskan kategori data/konteks yang akan dikirim.

- Graceful degradation: kegagalan internet atau provider tidak boleh membuat fitur lokal utama berhenti.

## 3. Profil Pengguna dan Lingkungan

### 3.1 Pengguna utama

PCC pada versi awal ditujukan untuk satu pengguna utama (single-user personal desktop). Pengguna memiliki pemahaman dasar IT/network, ingin memperluas pemahaman melalui implementasi, dan mengharapkan konfigurasi teknis dapat diakses tanpa memerlukan operasi server yang rumit.

### 3.2 Lingkungan target

| **Aspek**  | **Baseline**                                                                                             |
|------------|----------------------------------------------------------------------------------------------------------|
| Desktop OS | Windows 11 64-bit                                                                                        |
| Memori     | RAM 8 GB; penggunaan RAM aplikasi harus diprioritaskan.                                                  |
| GPU        | NVIDIA RTX 3050; model/VRAM belum ditentukan. GPU tidak menjadi dependensi MVP.                          |
| Smartphone | Android; versi dan vendor perangkat belum ditentukan.                                                    |
| Koneksi    | Internet tersedia untuk sinkronisasi/integrasi; fitur lokal tetap dapat digunakan offline.               |
| Arsitektur | Hybrid local-first. Data lokal tersimpan di laptop; layanan eksternal tetap berada pada sistem provider. |
| Penggunaan | Aplikasi berjalan otomatis saat startup Windows dan dapat tetap berada di system tray.                   |

### 3.3 Batas yang belum diketahui

Model CPU, kapasitas VRAM RTX 3050, kapasitas storage, versi Android, provider AI yang akan digunakan, bank/dompet digital, dan platform sosial belum ditetapkan. Karena itu, dokumen ini tidak mengunci integrasi provider tertentu maupun target performa final sebelum baseline perangkat diverifikasi.

## 4. Ruang Lingkup Produk

### 4.1 Termasuk dalam visi produk

| **Modul**         | **Kemampuan yang direncanakan**                                                                   | **Prioritas awal** |
|-------------------|---------------------------------------------------------------------------------------------------|--------------------|
| Core desktop      | Startup Windows, system tray, dashboard, konfigurasi, update, logging, backup/export.             | P0                 |
| Finance           | Transaksi pemasukan/pengeluaran, kategori, spending mingguan/bulanan, anggaran, akun saldo lokal. | P0                 |
| Tasks             | Todo, status, prioritas, deadline, label, pengingat lokal.                                        | P0                 |
| AI Chat           | Chat UI, provider manager, API key, pemilihan model, riwayat percakapan, internal tools.          | P1                 |
| Google Calendar   | Menampilkan agenda melalui OAuth scope read-only; reminder lokal dapat dibuat PCC.                | P1                 |
| GitHub            | Overview repository, issue/PR/activity yang dapat diakses dengan permission minimal.              | P1                 |
| AI Usage          | Pencatatan token yang diamati dari request PCC dan ringkasan usage provider jika tersedia.        | P1                 |
| Android Companion | Sinkronisasi ringkasan jumlah langkah dari Health Connect dengan izin baca.                       | P2                 |
| External finance  | Baca saldo/transaksi hanya melalui API resmi yang tersedia atau impor file.                       | P2                 |
| Account directory | Katalog layanan, username/ID, kategori, URL, catatan non-rahasia.                                 | P1                 |
| Social overview   | Statistik atau notifikasi yang diizinkan oleh API resmi dan akses akun.                           | P3                 |
| Intelligence      | Analisis lintas modul, ringkasan harian, rekomendasi tugas/budget, automasi terkontrol.           | P3                 |

### 4.2 Tidak termasuk pada baseline awal

- Scraping halaman internet banking, mengambil OTP, membaca SMS autentikasi, atau menyimpan kredensial bank.

- Menjalankan transaksi, transfer, pembayaran, trading, atau perubahan pada rekening eksternal.

- Mengirim posting, membalas pesan, menghapus konten, atau mengubah akun media sosial.

- Menyimpan password sebagai teks biasa atau menggantikan password manager khusus.

- Menjalankan LLM lokal secara default. GPU RTX 3050 belum menjadi dasar untuk menjanjikan inference lokal.

- Aplikasi iOS, multi-user/enterprise, dan public cloud SaaS.

- Menggunakan cookie/session browser atau endpoint privat untuk meniru akses subscription/API yang tidak disediakan provider.

### 4.3 Definisi prioritas

| **Kode** | **Arti**                                                                    |
|----------|-----------------------------------------------------------------------------|
| P0       | Wajib untuk fondasi dan MVP pertama; tanpa ini produk belum berguna.        |
| P1       | Penting untuk versi awal yang diperluas; dikerjakan setelah core stabil.    |
| P2       | Pengembangan lanjutan dengan dependensi API/perangkat tambahan.             |
| P3       | Fitur lanjutan/eksperimental; memerlukan validasi manfaat, izin, dan biaya. |

## 5. Modul dan Kebutuhan Produk

### 5.1 Dashboard utama

Dashboard memberi ringkasan tanpa menjadikan semua sumber data aktif secara bersamaan. Widget menampilkan data lokal atau cache sinkronisasi terakhir dengan label waktu pembaruan dan status koneksi.

- Ringkasan pengeluaran minggu/bulan berjalan dan sisa budget.

- Tugas terdekat, tugas terlambat, dan agenda kalender mendatang.

- Status sinkronisasi integrasi (berhasil, tertunda, perlu autentikasi, error).

- Ringkasan penggunaan AI dan aktivitas GitHub jika modul diaktifkan.

- Ringkasan langkah harian jika smartphone telah tersambung.

### 5.2 Finance Management

Pengguna dapat memasukkan transaksi secara manual, memilih kategori, akun, tanggal, nominal, dan catatan. Sistem menghitung total pemasukan, pengeluaran, net cash flow, serta perbandingan terhadap budget. Rekening eksternal yang terhubung hanya dibaca; sinkronisasi tidak boleh mengubah data di sumber.

### 5.3 Tasks & Calendar

Todo lokal merupakan data yang dikelola PCC. Calendar connector pada baseline adalah read-only terhadap Google Calendar. Reminder lokal PCC dapat dijadwalkan untuk task/event yang telah diizinkan pengguna, tanpa mengubah kalender cloud.

### 5.4 Developer & AI Usage

GitHub overview hanya menampilkan resource yang diizinkan oleh token/OAuth. AI Usage membedakan (a) token yang dicatat PCC pada request yang dikirim melalui PCC dan (b) usage agregat dari provider jika API usage resmi tersedia. Data yang tidak dapat diperoleh harus ditampilkan sebagai tidak tersedia, bukan diperkirakan sebagai angka pasti.

### 5.5 AI Assistant

- Satu chat interface dengan pengaturan provider, model, parameter, dan status koneksi.

- API mode sebagai jalur integrasi standar; kredensial disimpan melalui Windows Credential Manager atau proteksi OS setara.

- Subscription mode hanya melalui OAuth/SDK/fitur eksternal resmi yang memang didukung provider.

- AI dapat meminta tool read-only untuk membaca ringkasan data yang dipilih pengguna.

- Setiap tool write (jika kelak dibuat) harus memerlukan konfirmasi terpisah dan tidak termasuk MVP.

- Pengguna dapat menghapus conversation history dan mengatur apakah chat disimpan lokal.

- Aplikasi memberi estimasi/rekap penggunaan dan batas anggaran bila data harga/token tersedia.

### 5.6 Smartphone & Health

Android companion membaca data langkah dari Health Connect hanya setelah izin pengguna diberikan. Pada tahap awal, hanya ringkasan langkah harian yang dikirim ke PCC. Data kesehatan lain tidak diambil secara implisit dan memerlukan keputusan produk serta izin terpisah.

### 5.7 Account Directory & Social

Account Directory menyimpan metadata akun non-rahasia (kategori, nama layanan, username/identifier, URL, catatan). Password, recovery code, dan secret tidak disimpan di tabel ini. Social Overview bergantung penuh pada API, permission, dan kebijakan tiap platform; integrasi yang tidak didukung ditampilkan sebagai unavailable.

## 6. Alur Pengguna Utama

### 6.1 Startup dan tray

1\. Windows menjalankan PCC saat login bila pengguna mengaktifkan opsi autostart.

2\. Core memuat konfigurasi, database, dan scheduler ringan; UI tidak perlu dibuka otomatis.

3\. Ikon PCC muncul di system tray. Pengguna dapat membuka dashboard, menjalankan sinkronisasi, memeriksa status, atau keluar.

4\. Saat dashboard ditutup, aplikasi kembali ke tray; pengguna dapat memilih Quit untuk menghentikan core.

### 6.2 Mencatat transaksi

1\. Pengguna memilih Finance \> Add Transaction.

2\. Pengguna memasukkan nominal, tipe, kategori, akun lokal, tanggal, dan catatan opsional.

3\. PCC memvalidasi data dan menyimpan transaksi ke SQLite.

4\. Dashboard menghitung ulang rekap terkait tanpa koneksi internet.

### 6.3 Bertanya kepada AI

1\. Pengguna membuka AI Chat dan memilih provider/model yang telah dikonfigurasi.

2\. PCC menampilkan data/context yang akan dikirim sesuai pengaturan privasi.

3\. AI memilih tool read-only yang diizinkan, misalnya finance.get_weekly_summary.

4\. PCC memvalidasi permission dan menjalankan query lokal atau connector eksternal.

5\. Hasil tool dikirim ke provider LLM untuk penyusunan jawaban; jawaban dan penggunaan token dicatat sesuai pengaturan.

### 6.4 Sinkronisasi langkah dari Android

1\. Pengguna memberi izin READ_STEPS pada aplikasi Android companion.

2\. Companion mengambil agregat langkah untuk periode yang diminta.

3\. Data dikirim melalui saluran sinkronisasi terautentikasi dan dienkripsi.

4\. PCC memvalidasi sumber, waktu, dan duplikasi sebelum menyimpan ringkasan.

## 7. Struktur Navigasi dan Pengalaman

| **Area navigasi** | **Isi utama**                                                 |
|-------------------|---------------------------------------------------------------|
| Home              | Overview cards, status integrasi, shortcut.                   |
| Finance           | Transactions, accounts, categories, budgets, reports.         |
| Tasks             | Inbox, today, upcoming, completed, labels.                    |
| Calendar          | Local agenda, Google Calendar read-only view, reminders.      |
| Developer         | GitHub repositories, activity, issues/PR summary.             |
| AI Usage          | Providers, token/cost overview, usage timeline.               |
| AI Assistant      | Conversation, model/provider selector, tool access indicator. |
| Devices           | Android link, health summary, sync state.                     |
| Accounts          | Personal/work/academic/developer/social account directory.    |
| Settings          | Startup, modules, privacy, credentials, backup, diagnostics.  |

### 7.1 Prinsip UX

- Tampilan default ringkas dan cepat dipindai; detail dibuka atas permintaan.

- Satu WebView utama digunakan ulang untuk halaman utama, bukan membuat banyak window proses.

- Status data menampilkan sumber dan last updated timestamp.

- Aksi yang mengirim data ke cloud diberi indikator yang mudah dimengerti.

- Read-only integration diberi label jelas; fitur belum didukung tidak disamarkan sebagai error pengguna.

- Dashboard tetap berguna ketika offline dengan menandai data eksternal sebagai stale/offline.

## 8. Prioritas dan Roadmap

| **Tahap**                    | **Cakupan**                                                                                           | **Definition of Done tingkat produk**                                                                   |
|------------------------------|-------------------------------------------------------------------------------------------------------|---------------------------------------------------------------------------------------------------------|
| Phase 0 - Foundation         | Tauri/Rust/Svelte, SQLite, tray, autostart, settings, logging, performance harness.                   | Aplikasi dapat startup di Windows, berada di tray, membuka/menutup UI, dan lulus baseline RAM/CPU awal. |
| Phase 1 - Personal Core      | Finance, budgets, tasks, dashboard, account directory dasar, backup/export.                           | Data dapat dibuat, diubah, dicari, dihitung, diekspor, dan tetap tersedia offline.                      |
| Phase 2 - AI Experience      | Chat UI, provider manager, API key storage, conversation history, internal read tools, usage logging. | Pengguna dapat bertanya pada data lokal dengan provider API; permission dan context transparan.         |
| Phase 3 - External Ecosystem | Google Calendar, GitHub, Android companion/Health Connect, finance/social connectors yang layak.      | Setiap integrasi punya consent, scope minimum, status sync, error handling, dan revoke.                 |
| Phase 4 - Intelligence       | Ringkasan otomatis, analisis lintas modul, smart reminders, automation approval.                      | AI dapat menyusun insight terverifikasi dan automasi terkontrol tanpa akses berlebihan.                 |

> **Catatan roadmap:** Urutan tahap dapat disesuaikan. AI Chat UI dapat dibuat lebih awal sebagai kerangka, tetapi tool execution lintas modul harus mengikuti ketersediaan data dan permission.

## 9. Metrik Keberhasilan dan Kriteria Rilis

| **Metrik**        | **Target awal / metode**                                                                                                      |
|-------------------|-------------------------------------------------------------------------------------------------------------------------------|
| Idle memory       | Target engineering: \<=100 MiB untuk process group PCC saat tray-only, setelah stabil 5 menit; divalidasi pada laptop target. |
| Dashboard memory  | Target engineering: \<=300 MiB ketika dashboard utama terbuka tanpa AI chat.                                                  |
| AI chat memory    | Target engineering: \<=400 MiB untuk aplikasi PCC saat chat terbuka; penggunaan remote provider tidak dihitung.               |
| Idle CPU          | Rata-rata \<=0.5% total CPU selama periode observasi 5 menit setelah startup settle.                                          |
| Startup           | Core tray siap \<=3 detik P95 pada kondisi normal; dashboard warm-open \<=3 detik P95.                                        |
| Offline readiness | Finance, tasks, account directory, dan data lokal dapat dibuka/dikelola tanpa internet.                                       |
| Reliability       | Tidak kehilangan transaksi/task ketika aplikasi ditutup normal atau sinkronisasi gagal.                                       |
| Privacy           | Tidak ada kredensial di log, telemetry default off, dan persetujuan untuk data yang dikirim ke LLM.                           |

Angka RAM/CPU di atas adalah target awal yang harus diuji melalui prototype pada kondisi perangkat, versi Windows, dan workload yang terdokumentasi. Angka tersebut bukan klaim performa yang sudah terukur.

### 9.1 Gate rilis MVP

- Tidak ada critical/high security issue yang belum dimitigasi.

- Database migration, backup, restore, dan export diuji.

- Semua fitur P0 memiliki acceptance test yang lulus.

- Idle mode, dashboard mode, dan sinkronisasi memiliki laporan benchmark.

- Aplikasi dapat di-disable dari startup dan di-uninstall tanpa meninggalkan service tersembunyi.

- Privacy notice menjelaskan kategori data yang disimpan lokal dan dikirim ke provider.

## 10. Risiko, Ketergantungan, dan Asumsi

| **Risiko/ketergantungan**                              | **Dampak**                                            | **Mitigasi / respons**                                                         |
|--------------------------------------------------------|-------------------------------------------------------|--------------------------------------------------------------------------------|
| API bank tidak tersedia untuk akses pribadi/read-only. | Saldo/transaksi otomatis mungkin tidak dapat dibuat.  | Dukung CSV/manual import; hanya gunakan API resmi yang tersedia.               |
| API sosial dibatasi/berubah.                           | Data overview tidak lengkap atau integrasi dicabut.   | Connector per platform, scope minimum, status unsupported, no scraping.        |
| Subscription LLM tidak menyediakan API eksternal.      | Mode subscription tidak dapat dipanggil dari PCC.     | API mode sebagai jalur utama; subscription mode hanya jika didukung resmi.     |
| Data token/billing provider berbeda.                   | Dashboard usage tidak selalu dapat menyatukan metrik. | Pisahkan estimated PCC usage dan provider-reported usage.                      |
| WebView2 menambah penggunaan memori.                   | Idle/active footprint meningkat.                      | Tray-only startup, single WebView, profil halaman minimal, ukur process group. |
| Akses kesehatan sensitif.                              | Risiko privasi dan izin berlebihan.                   | Minta READ_STEPS saja untuk tahap pertama; consent dan revoke jelas.           |
| Token API bocor.                                       | Akses akun/provider disalahgunakan.                   | OS credential store, least privilege, redacted logs, revoke instructions.      |
| Sync conflict/duplicate.                               | Data rangkap atau inkonsisten.                        | External ID, idempotency key, source timestamp, reconciliation queue.          |

### 10.1 Asumsi

- Pengguna memiliki hak dan izin untuk mengakses seluruh akun eksternal yang dikoneksikan.

- Koneksi internet tersedia sewaktu sinkronisasi eksternal dilakukan.

- PCC adalah aplikasi single-user pada baseline awal.

- Windows 11 menyediakan WebView2 Runtime atau dapat dipasang melalui mekanisme distribusi yang sesuai.

- Android companion dapat dipasang dan diberi izin Health Connect oleh pengguna.

## 11. Keputusan Terbuka dan Glosarium

| **ID** | **Keputusan yang masih perlu ditetapkan**                                              | **Kapan perlu diputuskan**        |
|--------|----------------------------------------------------------------------------------------|-----------------------------------|
| OD-01  | CPU, VRAM, storage laptop dan versi build Windows.                                     | Sebelum benchmark prototype.      |
| OD-02  | Database encryption: SQLCipher penuh atau field-level encryption + DPAPI.              | Sebelum skema data final.         |
| OD-03  | Mekanisme sync Android: LAN-first saja atau relay cloud opsional.                      | Sebelum Phase 3.                  |
| OD-04  | Provider/model AI prioritas dan apakah provider memiliki integrasi subscription resmi. | Sebelum provider adapters.        |
| OD-05  | Daftar bank/e-wallet dan format CSV yang perlu didukung.                               | Sebelum finance integrations.     |
| OD-06  | Daftar platform social dan jenis statistik yang dibutuhkan.                            | Sebelum social connector.         |
| OD-07  | Apakah reminder hanya lokal atau perlu push/Android notifications.                     | Saat desain notification service. |
| OD-08  | Ambang RAM/CPU final setelah baseline build pertama.                                   | Setelah Phase 0 benchmark.        |

| **Istilah**      | **Definisi**                                                                         |
|------------------|--------------------------------------------------------------------------------------|
| Local-first      | Data utama yang dibuat pengguna disimpan di perangkat, bukan bergantung pada cloud.  |
| Hybrid           | Aplikasi lokal berintegrasi dengan layanan cloud dan/atau perangkat lain.            |
| MCP              | Model Context Protocol; standar untuk mengekspos tools/context ke aplikasi AI.       |
| Provider adapter | Lapisan yang menyamakan cara aplikasi berkomunikasi dengan berbagai provider AI/API. |
| Read-only        | Akses hanya untuk membaca; tidak mengubah data pada sistem sumber.                   |
| Process group    | Kumpulan proses yang dijalankan/terkait dengan aplikasi, termasuk proses WebView2.   |
| P95              | Persentil ke-95; ukuran agar performa tidak hanya dinilai dari nilai rata-rata.      |

## Referensi teknis dan sumber eksternal

Referensi di bawah digunakan untuk memvalidasi kemampuan platform dan batasan provider pada tanggal penyusunan. Detail API, versi SDK, scope, kebijakan, dan harga harus diperiksa ulang saat implementasi.

\[R1\] Tauri 2 Architecture. [Buka referensi](https://v2.tauri.app/concept/architecture/) — Menjelaskan kombinasi Rust dan system WebView.

\[R2\] Tauri 2 System Tray. [Buka referensi](https://v2.tauri.app/learn/system-tray/) — Dasar pengelolaan ikon tray dan menu.

\[R3\] Tauri 2 Autostart Plugin. [Buka referensi](https://v2.tauri.app/plugin/autostart/) — Plugin startup otomatis pada Windows.

\[R4\] Microsoft WebView2 Performance Best Practices. [Buka referensi](https://learn.microsoft.com/microsoft-edge/webview2/concepts/performance) — Proses WebView2 dan pertimbangan memori/instance.

\[R5\] Google Calendar API Scopes. [Buka referensi](https://developers.google.com/workspace/calendar/api/auth) — Scope read-only dan prinsip scope minimum.

\[R6\] Android Health Connect - Track Steps. [Buka referensi](https://developer.android.com/health-and-fitness/health-connect/features/steps) — Permission READ_STEPS dan alur izin.

\[R7\] GitHub REST API - Fine-grained Token Permissions. [Buka referensi](https://docs.github.com/en/rest/authentication/permissions-required-for-fine-grained-personal-access-tokens) — Permission token berbasis endpoint.

\[R8\] OpenAI Help - ChatGPT and API Billing. [Buka referensi](https://help-lb.openai.com/en/articles/9039756-managing-billing-for-chatgpt-and-the-api-platform) — Pemisahan billing ChatGPT dan API.

Akhir dokumen PRD

