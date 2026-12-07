> **Baseline v0.1 (23 Nov 2026), hasil konversi dari PCC_Dokumentasi_v0.1.docx.** Nama produk sekarang **Caecilia Atrium** (dulu "Personal Command Center / PCC"). Jika isi file ini bertentangan dengan `docs/decisions.md` atau `docs/errata.md`, ikuti kedua file itu.

# Bagian II — Software Requirements Specification (SRS)

*Kebutuhan fungsional, nonfungsional, antarmuka, data, keamanan, dan acceptance criteria.*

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

## 1. Pendahuluan

### 1.1 Tujuan dokumen

Dokumen SRS ini mendefinisikan perilaku dan batasan teknis Personal Command Center (PCC) versi baseline 0.1. Dokumen menjadi acuan implementasi, pengujian, dan evaluasi perubahan requirement. SRS diturunkan dari PRD PCC v0.1 dan harus diperbarui ketika keputusan produk atau integrasi berubah.

### 1.2 Ruang lingkup

PCC adalah desktop app Windows 11 dengan Android companion. Sistem menggabungkan data lokal (finance, tasks, account directory, pengaturan, conversation history opsional) dan konektor cloud (AI providers, Google Calendar, GitHub, dan integrasi lain apabila API serta permission mendukung). Versi awal berfokus pada local core, efisiensi resource, dan AI chat dengan akses tool read-only.

### 1.3 Konvensi requirement

| **Konvensi** | **Makna**                                                   |
|--------------|-------------------------------------------------------------|
| FR-nnn       | Functional Requirement.                                     |
| NFR-nnn      | Non-Functional Requirement.                                 |
| SEC-nnn      | Security/Privacy Requirement.                               |
| IF-nnn       | Interface Requirement.                                      |
| DATA-nnn     | Data Requirement.                                           |
| AC-nnn       | Acceptance Criterion.                                       |
| MUST         | Wajib dipenuhi untuk rilis yang menjadi target requirement. |
| SHOULD       | Sangat dianjurkan; deviasi harus dicatat.                   |
| MAY          | Opsional atau bergantung pada fase.                         |

### 1.4 Definisi dan singkatan

| **Istilah**     | **Definisi**                                                                       |
|-----------------|------------------------------------------------------------------------------------|
| PCC             | Personal Command Center.                                                           |
| MCP             | Model Context Protocol.                                                            |
| LLM             | Large Language Model.                                                              |
| OAuth 2.0       | Kerangka delegasi otorisasi untuk akses layanan eksternal.                         |
| PKCE            | Proof Key for Code Exchange; penguatan alur OAuth untuk public client.             |
| WebView2        | Runtime web Microsoft yang digunakan untuk rendering UI desktop berbasis web.      |
| Health Connect  | Platform Android untuk berbagi data kesehatan/aktivitas dengan izin per tipe data. |
| Source of truth | Sistem yang dianggap sumber resmi untuk suatu data.                                |
| Idempotency     | Sifat operasi yang diulang tidak menghasilkan duplikasi efek/data.                 |
| P95             | Persentil ke-95 dari kumpulan hasil pengukuran.                                    |

## 2. Deskripsi Sistem

### 2.1 Perspektif produk

PCC terdiri dari desktop application, local database, AI orchestration layer, integration adapters, dan Android companion. Desktop merupakan pusat akses pengguna dan penyimpan data lokal. Provider eksternal tetap menjadi source of truth untuk data yang berasal dari provider tersebut.

### 2.2 Kelas pengguna

| **Kelas**                        | **Hak akses**                                                                                             |
|----------------------------------|-----------------------------------------------------------------------------------------------------------|
| Primary user                     | Mengelola konfigurasi, data lokal, koneksi provider, permission, backup/restore, dan penggunaan AI.       |
| AI assistant (aktor non-manusia) | Tidak memiliki akun/hak akses mandiri. Hanya dapat memanggil tool yang diekspos PCC setelah policy check. |
| External provider                | Sistem luar yang menyediakan data/API. Tidak dipercaya secara implisit; response divalidasi dan dibatasi. |
| Android companion                | Mengirim data yang sudah diizinkan dan menerima status sinkronisasi minimum.                              |

### 2.3 Lingkungan operasi

| **Komponen**  | **Baseline teknis**                                                                                        |
|---------------|------------------------------------------------------------------------------------------------------------|
| Desktop OS    | Windows 11 64-bit.                                                                                         |
| Hardware      | RAM 8 GB; GPU NVIDIA RTX 3050; CPU dan VRAM belum ditentukan.                                              |
| Desktop shell | Tauri 2; kandidat implementasi final wajib lolos uji kompatibilitas dan benchmark.                         |
| Backend       | Rust; menangani domain logic, scheduler, storage access, secure commands, connectors.                      |
| Frontend      | Svelte + TypeScript; satu WebView utama yang digunakan ulang.                                              |
| Local storage | SQLite dengan migrasi skema; enkripsi at-rest wajib ditentukan sebelum rilis yang menyimpan data sensitif. |
| Android       | Companion native Kotlin; Health Connect untuk data langkah.                                                |
| Networking    | HTTPS/TLS untuk endpoint internet; local-network sync harus menggunakan autentikasi dan enkripsi.          |

### 2.4 Batasan desain

- Desktop harus dapat menjalankan fitur inti tanpa internet.

- Tidak boleh ada database server, Redis, container runtime, atau local inference runtime yang wajib hidup untuk fungsi dasar.

- AI provider dipanggil dari backend/secure adapter, bukan langsung dari Svelte dengan secret tertanam.

- WebView2 process group harus dihitung dalam pengukuran RAM aplikasi; jangan hanya mengukur proses Rust utama.

- Integrasi eksternal harus memakai API/scope resmi dan harus dapat direvoke.

## 3. Arsitektur Konseptual

> \[ Windows 11 Desktop \]  
> Tauri Shell + System Tray  
> \|-- Svelte / TypeScript UI (single WebView)  
> \|-- Rust Application Core  
> \|-- Domain Services: Finance, Tasks, Accounts, Calendar  
> \|-- Scheduler / Notification Service  
> \|-- Permission & Consent Manager  
> \|-- AI Orchestrator / Provider Adapters  
> \|-- Integration Adapters (Google, GitHub, etc.)  
> \|-- Local Data Access Layer  
> \|-- SQLite + schema migrations  
> \|-- OS Credential Store (secrets)  
>   
> \[ Android Companion \] -- authenticated encrypted sync --\> \[ Desktop Sync Endpoint \]  
>   
> \[ External Providers \] \<--- HTTPS/OAuth/API ---\> \[ PCC Connectors \]

### 3.1 Tanggung jawab komponen

| **Komponen**      | **Tanggung jawab**                                                      | **Batas**                                                                             |
|-------------------|-------------------------------------------------------------------------|---------------------------------------------------------------------------------------|
| Tauri shell       | Startup, window lifecycle, tray, native notifications, secure IPC.      | Tidak menaruh business logic kompleks di frontend.                                    |
| Svelte UI         | Dashboard, forms, charts, chat, settings, status integration.           | Tidak menyimpan API secret atau memanggil external API secara langsung dengan secret. |
| Rust core         | Validasi, business rules, background jobs, database, permission checks. | Semua operasi sensitif harus melalui command/service yang tervalidasi.                |
| SQLite            | Data lokal dan cache sinkronisasi.                                      | Bukan tempat menyimpan API secret plaintext.                                          |
| AI Orchestrator   | Provider routing, context assembly, token usage capture, tool calls.    | Tidak boleh melewati permission layer atau menganggap output LLM tepercaya.           |
| MCP adapter       | Mengekspos/mengonsumsi tools dengan kontrak terkontrol.                 | MCP process tidak berjalan permanen bila tidak dibutuhkan.                            |
| Android companion | Membaca data yang dipilih dan mengirim ringkasan terautentikasi.        | Tidak meminta permission kesehatan yang tidak dipakai.                                |

### 3.2 Aturan integrasi AI dan MCP

- AI tidak boleh mengakses SQLite secara langsung; akses melalui domain tools yang memiliki schema dan policy.

- Tool registry harus mendeklarasikan input schema, output schema, klasifikasi data, dan permission yang diperlukan.

- Default tool set bersifat read-only. Operasi write tidak disediakan pada MVP.

- MCP server eksternal hanya dijalankan saat dibutuhkan dan harus terdaftar/diizinkan pengguna.

- Tool response dianggap input tidak tepercaya; output disanitasi dan divalidasi sebelum dipakai sebagai perintah berikutnya.

- AI tidak boleh mengeksekusi instruksi yang berasal dari isi data eksternal seolah-olah itu kebijakan sistem (prompt injection defense).

## 4. Kebutuhan Antarmuka Eksternal

| **ID** | **Antarmuka**          | **Kebutuhan**                                                                                                                              |
|--------|------------------------|--------------------------------------------------------------------------------------------------------------------------------------------|
| IF-001 | Desktop UI             | Harus menyediakan navigasi modul, status koneksi, last sync, empty/error states, dan pengaturan privasi.                                   |
| IF-002 | Windows system tray    | Menu minimal: Open Dashboard, Sync Now, Pause/Resume Sync (opsional), Settings, Quit.                                                      |
| IF-003 | Native notifications   | Pengingat task/event lokal; notification content tidak menampilkan data sensitif secara default.                                           |
| IF-004 | OAuth provider         | Authorization Code + PKCE untuk public desktop client jika didukung; redirect URI/loopback/deep-link harus mengikuti dokumentasi provider. |
| IF-005 | AI APIs                | Adapter untuk endpoint API yang didokumentasikan; support streaming optional; capture usage metadata jika response menyediakan.            |
| IF-006 | Google Calendar        | Gunakan scope minimum read-only untuk membaca event; tidak menulis/mengubah kalender pada baseline.                                        |
| IF-007 | GitHub                 | Gunakan fine-grained permission/token dengan akses baca minimum terhadap resource yang dipilih.                                            |
| IF-008 | Android Health Connect | READ_STEPS saja untuk tahap pertama; pengguna dapat grant/revoke izin.                                                                     |
| IF-009 | Finance provider       | Hanya API resmi yang menyediakan akses baca sesuai kebijakan provider; fallback impor CSV/manual.                                          |
| IF-010 | Social provider        | Hanya API resmi dengan OAuth/permission yang sesuai; fitur ditandai unsupported bila akses tidak tersedia.                                 |
| IF-011 | Sync channel Android   | Pesan harus menggunakan TLS atau enkripsi end-to-end/transport setara, authentication, replay protection, dan schema validation.           |
| IF-012 | Credential store       | Integrasi dengan Windows Credential Manager atau fasilitas OS yang memberikan proteksi setara.                                             |

### 4.1 Kebijakan koneksi

- Semua endpoint internet harus memakai HTTPS dengan TLS 1.2 atau lebih baru.

- Redirect OAuth harus memvalidasi state dan PKCE verifier/challenge.

- Token dengan permission write tidak boleh diminta bila fitur hanya membutuhkan read.

- Rate limit, 401, 403, 404, 429, timeout, dan provider outage harus dipetakan menjadi status terpisah.

- Retry hanya untuk error transien, menggunakan exponential backoff + jitter dan batas percobaan.

## 5. Kebutuhan Fungsional

Requirement berikut adalah baseline yang dapat diuji. Status fase menunjukkan kapan requirement direncanakan untuk diimplementasikan, bukan jaminan ketersediaan API dari provider.

### 5.1 Core Application

| **ID** | **Requirement**                                                                                           | **Fase** |
|--------|-----------------------------------------------------------------------------------------------------------|----------|
| FR-001 | PCC harus dapat dijalankan otomatis saat login Windows apabila opsi autostart diaktifkan pengguna.        | P0       |
| FR-002 | Setelah startup, PCC harus dapat berada dalam system tray tanpa membuka dashboard secara otomatis.        | P0       |
| FR-003 | Pengguna harus dapat membuka, menyembunyikan, dan keluar penuh dari PCC melalui tray/menu.                | P0       |
| FR-004 | PCC harus menyediakan pengaturan untuk mengaktifkan/menonaktifkan autostart.                              | P0       |
| FR-005 | Pengguna harus dapat mengaktifkan atau menonaktifkan modul/integrasi secara independen.                   | P0       |
| FR-006 | PCC harus menampilkan status modul, koneksi, sinkronisasi terakhir, dan error yang dapat ditindaklanjuti. | P0       |
| FR-007 | PCC harus menyediakan export data lokal ke format terbuka (minimal CSV untuk tabel transaksi dan tugas).  | P0       |
| FR-008 | PCC harus menyediakan backup dan restore database dengan validasi integritas.                             | P1       |
| FR-009 | PCC harus mendukung penggunaan finance, tasks, dan account directory saat offline.                        | P0       |
| FR-010 | Pengguna harus dapat memilih apakah conversation history disimpan atau tidak.                             | P1       |

### 5.2 Finance Management

| **ID** | **Requirement**                                                                                                                | **Fase** |
|--------|--------------------------------------------------------------------------------------------------------------------------------|----------|
| FR-011 | Pengguna harus dapat membuat, membaca, memperbarui, dan menghapus transaksi lokal.                                             | P0       |
| FR-012 | Transaksi harus memiliki tipe income/expense, nominal positif, mata uang, tanggal, kategori, akun lokal, dan catatan opsional. | P0       |
| FR-013 | PCC harus menyediakan kategori transaksi yang dapat dikelola pengguna.                                                         | P0       |
| FR-014 | PCC harus menghitung total income, expense, dan net flow untuk rentang tanggal terpilih.                                       | P0       |
| FR-015 | PCC harus menampilkan ringkasan spending mingguan dan bulanan.                                                                 | P0       |
| FR-016 | Pengguna harus dapat membuat budget bulanan dan mingguan per kategori atau keseluruhan.                                        | P0       |
| FR-017 | PCC harus menampilkan penggunaan budget dan sisa budget berdasarkan transaksi yang valid.                                      | P0       |
| FR-018 | PCC harus mendukung akun keuangan lokal (cash/wallet/account label) untuk pencatatan manual.                                   | P0       |
| FR-019 | Konektor keuangan eksternal, bila tersedia, harus beroperasi read-only pada baseline.                                          | P2       |
| FR-020 | PCC harus mendukung impor transaksi dari CSV melalui mapping kolom dan preview sebelum commit.                                 | P1       |
| FR-021 | Impor/sinkronisasi harus mendeteksi potensi duplikasi berdasarkan external ID atau fingerprint yang dapat dikonfigurasi.       | P1       |

### 5.3 Tasks & Calendar

| **ID** | **Requirement**                                                                                                     | **Fase** |
|--------|---------------------------------------------------------------------------------------------------------------------|----------|
| FR-022 | Pengguna harus dapat membuat, membaca, memperbarui, menghapus, dan menyelesaikan task lokal.                        | P0       |
| FR-023 | Task harus mendukung judul, deskripsi, status, prioritas, due date, label, created_at, dan updated_at.              | P0       |
| FR-024 | PCC harus menyediakan filter task berdasarkan status, tanggal, prioritas, dan label.                                | P0       |
| FR-025 | PCC harus mengirim native notification untuk reminder task lokal sesuai preferensi pengguna.                        | P1       |
| FR-026 | Google Calendar connector harus dapat membaca daftar kalender/event sesuai scope read-only yang diberikan pengguna. | P1       |
| FR-027 | PCC harus menampilkan event cloud dengan penanda source dan last synced time.                                       | P1       |
| FR-028 | PCC tidak boleh membuat, mengubah, atau menghapus event Google Calendar pada baseline.                              | P1       |
| FR-029 | PCC harus membedakan event cloud read-only dari reminder/task lokal.                                                | P1       |

### 5.4 Account Directory

| **ID** | **Requirement**                                                                                                             | **Fase** |
|--------|-----------------------------------------------------------------------------------------------------------------------------|----------|
| FR-030 | Pengguna harus dapat membuat dan mengelola entri akun berdasarkan kategori personal, work, academic, developer, dan social. | P1       |
| FR-031 | Entri account directory harus menyimpan nama layanan, username/identifier opsional, URL, catatan, kategori, dan tag.        | P1       |
| FR-032 | Account directory tidak boleh menyimpan password, OTP seed, recovery code, atau API secret sebagai plaintext.               | P1       |
| FR-033 | Pengguna harus dapat mencari dan memfilter entri account directory.                                                         | P1       |

### 5.5 GitHub & Developer Overview

| **ID** | **Requirement**                                                                                                | **Fase** |
|--------|----------------------------------------------------------------------------------------------------------------|----------|
| FR-034 | PCC harus dapat menampilkan daftar repository yang tersedia melalui izin/token yang telah diberikan.           | P1       |
| FR-035 | PCC harus dapat menampilkan metadata repository dan aktivitas/issue/PR yang didukung endpoint terpilih.        | P1       |
| FR-036 | Token GitHub harus dibatasi dengan fine-grained permissions dan tidak meminta write permission untuk overview. | P1       |
| FR-037 | PCC harus menampilkan waktu sinkronisasi dan batasan visibility/rate-limit bila diketahui.                     | P1       |

### 5.6 AI Provider & Usage

| **ID** | **Requirement**                                                                                                                | **Fase** |
|--------|--------------------------------------------------------------------------------------------------------------------------------|----------|
| FR-038 | PCC harus menyediakan interface untuk menambah, mengubah, menguji, dan menghapus konfigurasi provider AI.                      | P1       |
| FR-039 | PCC harus menyimpan API key di OS credential store atau proteksi OS setara, bukan di SQLite/log/frontend bundle.               | P1       |
| FR-040 | PCC harus memungkinkan pengguna memilih provider dan model dari daftar model yang didukung adapter.                            | P1       |
| FR-041 | PCC harus mendukung chat request melalui API provider resmi.                                                                   | P1       |
| FR-042 | PCC harus menangkap input/output token dari response/provider usage bila tersedia.                                             | P1       |
| FR-043 | PCC harus mencatat usage PCC untuk setiap request yang melewati AI Orchestrator, dengan label actual/estimated/unavailable.    | P1       |
| FR-044 | PCC harus menampilkan penggunaan per provider, model, tanggal, dan periode billing jika data tersedia.                         | P1       |
| FR-045 | PCC harus membedakan data token request PCC dari laporan usage akun provider.                                                  | P1       |
| FR-046 | PCC harus mendukung batas anggaran/kuota lokal dan memberi peringatan saat ambang tercapai.                                    | P1       |
| FR-047 | PCC hanya boleh menyediakan subscription authentication apabila provider menawarkan mekanisme eksternal resmi yang kompatibel. | P2       |
| FR-048 | PCC tidak boleh mengambil cookie browser, session token, atau memakai endpoint privat untuk menghindari batas API/provider.    | P0       |

### 5.7 AI Chat & Tool Execution

| **ID** | **Requirement**                                                                                                     | **Fase** |
|--------|---------------------------------------------------------------------------------------------------------------------|----------|
| FR-049 | PCC harus menyediakan chat UI dengan percakapan, pemilihan provider/model, status request, dan error state.         | P1       |
| FR-050 | PCC harus menampilkan indikator ketika pesan atau context dikirim ke provider eksternal.                            | P1       |
| FR-051 | PCC harus menyediakan pengaturan kategori data lokal yang boleh dimasukkan ke context AI.                           | P1       |
| FR-052 | AI hanya boleh memanggil tools yang terdaftar, tervalidasi, dan diizinkan oleh permission manager.                  | P1       |
| FR-053 | MVP hanya mengekspos tools read-only untuk Finance, Tasks, Calendar, GitHub, dan AI Usage sesuai modul aktif.       | P1       |
| FR-054 | PCC harus memvalidasi input tool terhadap schema dan membatasi ukuran output.                                       | P1       |
| FR-055 | PCC harus menampilkan nama tool dan ringkasan data yang diambil ketika relevan.                                     | P1       |
| FR-056 | PCC harus meminta konfirmasi eksplisit untuk setiap future tool yang dapat mengubah data lokal atau eksternal.      | P3       |
| FR-057 | PCC harus menyediakan penghapusan riwayat percakapan lokal.                                                         | P1       |
| FR-058 | PCC harus menangani tool timeout, provider refusal, malformed response, dan tool error tanpa menghentikan aplikasi. | P1       |

### 5.8 Android & Health

| **ID** | **Requirement**                                                                                                 | **Fase** |
|--------|-----------------------------------------------------------------------------------------------------------------|----------|
| FR-059 | Android companion harus meminta izin Health Connect hanya untuk tipe data yang dibutuhkan.                      | P2       |
| FR-060 | Tahap pertama Android companion hanya meminta READ_STEPS dan tidak meminta WRITE_STEPS.                         | P2       |
| FR-061 | Companion harus dapat mengirim agregat langkah harian dengan tanggal, sumber, dan waktu sinkronisasi.           | P2       |
| FR-062 | Desktop harus memvalidasi autentikasi, timestamp, payload schema, dan duplikasi sebelum menyimpan data langkah. | P2       |
| FR-063 | Pengguna harus dapat memutus koneksi companion dan menghapus data health yang tersimpan di PCC.                 | P2       |

### 5.9 Integrasi keuangan & sosial

| **ID** | **Requirement**                                                                                       | **Fase** |
|--------|-------------------------------------------------------------------------------------------------------|----------|
| FR-064 | Konektor keuangan harus menggunakan API resmi atau impor file; scraping login/OTP/browser dilarang.   | P2       |
| FR-065 | Semua konektor keuangan eksternal harus read-only kecuali requirement baru disetujui secara terpisah. | P2       |
| FR-066 | Social connector hanya boleh menggunakan API resmi dan permission yang diizinkan platform.            | P3       |
| FR-067 | PCC harus menampilkan status unsupported ketika data tidak tersedia dari API/izin provider.           | P2       |
| FR-068 | PCC tidak boleh membuat posting, membalas, menghapus, atau mengubah media sosial pada baseline.       | P3       |

## 6. Kebutuhan Data

### 6.1 Entitas inti

| **Entitas**            | **Field penting**                                                                                                | **Aturan/relasi**                                                                                |
|------------------------|------------------------------------------------------------------------------------------------------------------|--------------------------------------------------------------------------------------------------|
| Transaction            | id, type, amount_minor, currency, date, category_id, account_id, note, source, created_at, updated_at.           | amount_minor harus positif; type menentukan income/expense. FK ke Category dan FinancialAccount. |
| Category               | id, name, type, parent_id, color, is_active.                                                                     | Kategori income/expense; parent bersifat opsional.                                               |
| FinancialAccount       | id, name, account_type, currency, opening_balance, is_archived.                                                  | Akun pencatatan lokal; jangan simpan credential bank.                                            |
| Budget                 | id, period_type, start_date, end_date, amount_minor, currency, category_id.                                      | period_type weekly/monthly/custom; category nullable untuk total budget.                         |
| Task                   | id, title, description, status, priority, due_at, labels, created_at, updated_at.                                | Status dan priority dibatasi enum; task lokal.                                                   |
| CalendarEventCache     | id, provider, external_id, title, start_at, end_at, timezone, last_synced_at.                                    | Cache read-only; unique(provider, external_id).                                                  |
| ServiceAccount         | id, category, service_name, username, url, notes, tags.                                                          | Tidak menyimpan secret/password.                                                                 |
| Integration            | id, provider, enabled, auth_state, scopes, last_sync_at, sync_status.                                            | Credential value disimpan di OS store; DB hanya menyimpan reference/key name.                    |
| SyncJob/SyncHistory    | id, provider, started_at, finished_at, status, cursor, error_code.                                               | Error message harus di-redact; mendukung retry/idempotency.                                      |
| AIProviderConfig       | id, provider, model, endpoint_type, credential_ref, enabled, created_at.                                         | credential_ref menunjuk OS credential store.                                                     |
| AIConversation/Message | id, conversation_id, role, content, provider, model, created_at.                                                 | Simpan hanya sesuai preferensi; jangan simpan secrets atau raw credentials.                      |
| TokenUsage             | id, request_id, provider, model, input_tokens, output_tokens, source_type, estimated_cost, currency, created_at. | source_type actual/estimated/provider_reported/unavailable; tidak mengklaim angka tak terukur.   |
| DailyHealth            | id, date, metric, value, unit, source, synced_at.                                                                | Versi awal metric=steps; minimisasi data.                                                        |

### 6.2 Prinsip skema dan integritas

- Gunakan UUID/ULID atau primary key integer yang stabil; ID eksternal disimpan terpisah.

- Gunakan UTC untuk timestamp tersimpan; tampilkan sesuai timezone lokal Asia/Jakarta kecuali user mengubah preferensi.

- Nilai uang disimpan sebagai integer minor units (mis. rupiah integer) atau decimal fixed-point; jangan gunakan floating point biner untuk akuntansi.

- Setiap konektor harus menyimpan external_id dan source provider untuk upsert idempotent.

- Gunakan schema migration versioned dan transaksi database untuk perubahan multi-record.

- Data yang telah dihapus harus dihapus dari index/cache PCC, sesuai batas retensi dan backup yang diinformasikan.

### 6.3 Retensi dan ekspor

Pengguna harus dapat mengekspor data inti dalam format yang dapat dibaca mesin. Conversation history, sync history, cache eksternal, dan health summary harus memiliki kebijakan retensi yang dapat dikonfigurasi atau dibersihkan. Backup harus dapat dipulihkan dan pemeriksaan integritas dijalankan sebelum restore final.

## 7. Kebutuhan Nonfungsional

| **ID**  | **Kategori**          | **Requirement dan metode verifikasi**                                                                                                     |
|---------|-----------------------|-------------------------------------------------------------------------------------------------------------------------------------------|
| NFR-001 | RAM idle              | Process group PCC tray-only ditargetkan \<=100 MiB working set setelah 5 menit settle; ukur P95 selama 10 menit pada laptop target.       |
| NFR-002 | RAM dashboard         | Process group PCC dengan dashboard terbuka dan idle ditargetkan \<=300 MiB; ukur tanpa browser lain yang dijadikan bagian PCC.            |
| NFR-003 | RAM AI chat           | Process group PCC saat AI chat terbuka ditargetkan \<=400 MiB, tidak termasuk penggunaan server/provider remote.                          |
| NFR-004 | CPU idle              | Rata-rata pemakaian CPU total \<=0.5% selama 5 menit setelah startup settle; tidak boleh ada busy loop.                                   |
| NFR-005 | Background polling    | Interval polling default minimal 15 menit kecuali provider/pengguna memerlukan frekuensi lain; tidak ada polling agresif saat modul idle. |
| NFR-006 | Startup               | Tray/core siap \<=3 detik P95 dalam kondisi normal; dashboard warm-open \<=3 detik P95.                                                   |
| NFR-007 | Respons UI            | Interaksi form lokal umum memberikan feedback \<=150 ms P95 pada dataset uji yang ditentukan; operasi berat dipindahkan ke background.    |
| NFR-008 | Offline               | Finance, Tasks, Account Directory, Settings, dan data lokal tersedia tanpa internet.                                                      |
| NFR-009 | Reliabilitas          | Tidak kehilangan committed transaction saat aplikasi keluar normal; sinkronisasi yang gagal dapat diulang tanpa duplikasi.                |
| NFR-010 | Skalabilitas personal | MVP diuji minimal dengan 50.000 transaksi, 5.000 task, dan 10.000 cache event sebagai dataset sintetis.                                   |
| NFR-011 | Kompatibilitas        | Build target Windows 11 64-bit dan Android version minimum akan ditetapkan pada technical design setelah uji perangkat.                   |
| NFR-012 | Maintainability       | Domain service terpisah dari connector; setiap connector memiliki interface, tests, error mapping, dan dokumentasi scope.                 |
| NFR-013 | Portability provider  | Penambahan provider AI tidak boleh mengharuskan perubahan pada modul Finance/Tasks.                                                       |
| NFR-014 | Accessibility         | Kontras teks memadai, keyboard navigation, focus state, label input, dan scalable UI.                                                     |
| NFR-015 | Observability         | Log terstruktur, local-only secara default, dapat di-export pengguna setelah redaction.                                                   |
| NFR-016 | Update                | Update harus bertanda tangan/terverifikasi sesuai dukungan distribusi; kegagalan update tidak boleh merusak database.                     |

> **Catatan target performa:** Angka RAM/CPU merupakan target engineering awal, bukan hasil benchmark. Bila prototype tidak memenuhi target, lakukan profiling dan optimasi sebelum mengubah target; setiap perubahan target harus memiliki alasan dan hasil ukur.

## 8. Keamanan dan Privasi

| **ID**  | **Kebutuhan keamanan**                                                                                                                                                                                   |
|---------|----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| SEC-001 | API key, OAuth refresh token, dan credential lain harus disimpan melalui Windows Credential Manager atau proteksi OS setara; tidak boleh tersimpan plaintext di SQLite, log, file config, atau frontend. |
| SEC-002 | Database lokal harus dienkripsi at-rest sebelum rilis yang menyimpan data sensitif. Pilihan implementasi (SQLCipher atau enkripsi field/volume dengan DPAPI) harus diputuskan dan diuji.                 |
| SEC-003 | Backup yang berisi data sensitif harus dienkripsi dan memerlukan proteksi kunci yang sesuai.                                                                                                             |
| SEC-004 | OAuth flow harus memvalidasi state, menggunakan PKCE bila didukung, membatasi redirect URI, dan meminta scope minimum.                                                                                   |
| SEC-005 | Integrasi eksternal read-only secara default; token dengan write permission dilarang pada baseline.                                                                                                      |
| SEC-006 | PCC harus menyediakan disconnect/revoke workflow dan menghapus token lokal saat pengguna memutus koneksi.                                                                                                |
| SEC-007 | Log harus melakukan redaction terhadap API key, access/refresh token, auth code, personal notes, dan payload kesehatan.                                                                                  |
| SEC-008 | Tidak ada telemetry/analytics pihak ketiga yang aktif secara default.                                                                                                                                    |
| SEC-009 | Sebelum mengirim context ke LLM, PCC harus menampilkan kategori data yang akan dikirim dan menyediakan pilihan untuk menolak.                                                                            |
| SEC-010 | Output LLM, tool response, dan data dari provider harus dianggap tidak tepercaya; jangan dieksekusi sebagai kode atau instruksi privileged.                                                              |
| SEC-011 | Tool permission harus berbasis allowlist; setiap tool memiliki klasifikasi read/write dan ruang lingkup data.                                                                                            |
| SEC-012 | Aksi write yang mungkin ditambahkan pada fase selanjutnya harus menampilkan preview dan memerlukan konfirmasi pengguna per aksi.                                                                         |
| SEC-013 | Local sync endpoint harus memakai pairing/secret unik, autentikasi, TLS/enkripsi, expiry, dan proteksi replay.                                                                                           |
| SEC-014 | Aplikasi harus menyediakan penghapusan data lokal per modul dan penghapusan seluruh data aplikasi dengan peringatan backup.                                                                              |

### 8.1 Model ancaman awal

| **Ancaman**                                  | **Kontrol utama**                                                                              |
|----------------------------------------------|------------------------------------------------------------------------------------------------|
| Malware membaca token dari file konfigurasi. | OS credential store, ACL file, tidak menyimpan secret plaintext.                               |
| Log/debug dump berisi data sensitif.         | Redaction, opt-in diagnostics, scrub export.                                                   |
| Prompt injection dalam issue/commit/event.   | Treat external text as data; tool allowlist; no privileged action from model-only instruction. |
| OAuth scope terlalu luas.                    | Least privilege, scope review, token revoke, koneksi per-modul.                                |
| Sync request palsu/replay.                   | Pairing, per-device key, timestamp/nonce, request signature or authenticated transport.        |
| Database/backup dicuri.                      | Encryption at rest, encrypted backup, Windows account protection.                              |
| Provider/API tidak tersedia.                 | Timeout, backoff, cache, manual retry, local features remain online.                           |

## 9. Penanganan Error dan Observabilitas

| **Kondisi**             | **Perilaku yang diharapkan**                                                                       |
|-------------------------|----------------------------------------------------------------------------------------------------|
| Internet offline        | Data lokal tetap dapat digunakan; connector menampilkan Offline dan mempertahankan cache terakhir. |
| OAuth expired/revoked   | Status Needs Re-auth; jangan terus mengulang request; sediakan reconnect.                          |
| HTTP 401/403            | Tampilkan auth/permission problem tanpa mengungkap token.                                          |
| HTTP 429                | Hormati Retry-After jika ada dan gunakan exponential backoff.                                      |
| Provider 5xx/timeout    | Tandai temporary failure, cache last-known data, manual retry tersedia.                            |
| Malformed JSON/schema   | Tolak payload, catat error code aman, jangan mengubah database secara parsial.                     |
| Database locked/corrupt | Tampilkan pesan actionable, backup recovery path, dan jangan hapus database otomatis.              |
| LLM tool call invalid   | Validasi input, tolak tool call, jelaskan tool error; tidak boleh menjalankan command arbitrer.    |
| Sync duplicate/conflict | Gunakan idempotency; tampilkan conflict queue apabila tidak dapat diselesaikan otomatis.           |

### 9.1 Logging

- Gunakan structured logs dengan timestamp, severity, component, correlation_id, dan error_code.

- Jangan log credential, payload sensitif, full prompt, atau data rekening secara default.

- Log disimpan lokal dengan batas ukuran dan retensi.

- Pengguna dapat memilih membuat diagnostic bundle setelah melihat daftar kategori data yang disertakan.

## 10. Use Case dan Acceptance Criteria

### 10.1 UC-01 - Startup dan tray

| **Elemen** | **Deskripsi**                                                                                               |
|------------|-------------------------------------------------------------------------------------------------------------|
| Aktor      | Primary user / Windows startup.                                                                             |
| Prakondisi | Autostart telah diaktifkan.                                                                                 |
| Alur utama | Windows login -\> PCC core start -\> load config/database -\> tray icon visible -\> no dashboard auto-open. |
| Alternatif | Jika database gagal dibuka, tampilkan status error dan tawarkan diagnostics/restore path.                   |
| Hasil      | PCC siap menerima perintah tray tanpa UI aktif.                                                             |

### 10.2 UC-02 - Catat transaksi

| **Elemen** | **Deskripsi**                                                                                         |
|------------|-------------------------------------------------------------------------------------------------------|
| Aktor      | Primary user.                                                                                         |
| Prakondisi | Database dapat diakses.                                                                               |
| Alur utama | Finance -\> Add -\> isi field valid -\> preview -\> save -\> update summary.                          |
| Alternatif | Nominal invalid/kategori tidak cocok -\> pesan validasi; database error -\> tidak mengonfirmasi save. |
| Hasil      | Satu transaksi tersimpan dan terlihat pada rekap.                                                     |

### 10.3 UC-03 - Tanya AI atas data lokal

| **Elemen** | **Deskripsi**                                                                                                                                                                          |
|------------|----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| Aktor      | Primary user, AI provider, internal tool registry.                                                                                                                                     |
| Prakondisi | Provider dikonfigurasi; user memberi izin context Finance/Tasks.                                                                                                                       |
| Alur utama | User kirim pertanyaan -\> tampilkan data categories -\> orchestrator pilih read tool -\> permission check -\> query terstruktur -\> provider response -\> tampilkan jawaban dan usage. |
| Alternatif | Provider offline -\> pesan error; permission ditolak -\> jawab tanpa data privat; tool schema invalid -\> tool reject.                                                                 |
| Hasil      | Jawaban didukung data tool; sumber dan timestamp dapat ditelusuri.                                                                                                                     |

### 10.4 UC-04 - Calendar read-only

| **Elemen** | **Deskripsi**                                                                                    |
|------------|--------------------------------------------------------------------------------------------------|
| Aktor      | Primary user, Google Calendar.                                                                   |
| Prakondisi | OAuth terhubung dengan scope read-only.                                                          |
| Alur utama | User connect -\> OAuth consent -\> fetch event -\> cache -\> render with source/time.            |
| Alternatif | Scope tidak cukup/consent dicabut -\> Needs Re-auth/Permission; cache lama tetap ditandai stale. |
| Hasil      | Event tampil; tidak ada write request dikirim ke Calendar API.                                   |

### 10.5 UC-05 - Sync langkah Android

| **Elemen** | **Deskripsi**                                                                                                                             |
|------------|-------------------------------------------------------------------------------------------------------------------------------------------|
| Aktor      | Primary user, Android companion, Health Connect, desktop PCC.                                                                             |
| Prakondisi | READ_STEPS diberikan; pairing device valid.                                                                                               |
| Alur utama | Companion baca agregat langkah -\> buat payload bertanggal -\> kirim terenkripsi -\> desktop autentikasi/validasi -\> upsert DailyHealth. |
| Alternatif | Izin dicabut -\> sync berhenti; payload replay/invalid -\> reject; jaringan putus -\> retry terjadwal.                                    |
| Hasil      | Ringkasan langkah disimpan tanpa data kesehatan tambahan.                                                                                 |

### 10.6 Acceptance criteria awal

| **ID** | **Given / When / Then**                                                                                                                  |
|--------|------------------------------------------------------------------------------------------------------------------------------------------|
| AC-001 | Given autostart aktif, when Windows login, then PCC tampil pada tray dan dashboard tidak terbuka otomatis.                               |
| AC-002 | Given autostart nonaktif, when Windows login, then PCC tidak diluncurkan otomatis.                                                       |
| AC-003 | Given transaksi dengan field valid, when disimpan, then transaksi muncul sekali pada daftar dan total spending berubah benar.            |
| AC-004 | Given rentang minggu/bulan, when summary dibuka, then semua transaksi dalam batas tanggal dihitung tepat dan timezone konsisten.         |
| AC-005 | Given tidak ada internet, when Finance/Tasks dibuka, then data lokal dapat dibaca dan diubah.                                            |
| AC-006 | Given Google Calendar scope read-only, when sync dilakukan, then event terbaca dan tidak ada operasi create/update/delete.               |
| AC-007 | Given token GitHub read-only, when overview diminta, then resource yang diizinkan terlihat dan tidak ada write endpoint dipanggil.       |
| AC-008 | Given API key disimpan, when file DB/log/frontend bundle diperiksa, then nilai secret tidak ditemukan dalam bentuk plaintext.            |
| AC-009 | Given AI context disabled, when user bertanya, then data module tersebut tidak dikirim ke provider dan tidak ada tool query ke data itu. |
| AC-010 | Given AI meminta tool di luar allowlist, when orchestrator memproses, then tool ditolak dan tidak ada side effect.                       |
| AC-011 | Given provider mengembalikan token usage, when request selesai, then usage tersimpan dengan provider/model/source type yang tepat.       |
| AC-012 | Given token usage tidak tersedia, when overview dibuka, then nilai ditandai unavailable/estimated dan tidak diklaim actual.              |
| AC-013 | Given Android hanya memberi READ_STEPS, when sync berlangsung, then hanya ringkasan langkah yang disimpan.                               |
| AC-014 | Given internet putus saat sync, when job retry, then data tidak terduplikasi.                                                            |
| AC-015 | Given tray-only idle state, when benchmark dijalankan, then RAM/CPU dicatat dan dibandingkan dengan target NFR-001/NFR-004.              |

## 11. Traceability Matrix

| **Sasaran PRD**          | **Requirement SRS terkait**                                                 |
|--------------------------|-----------------------------------------------------------------------------|
| G-01 Finance & budgeting | FR-011 sampai FR-021; DATA-Transaction/Category/Budget; AC-003/004.         |
| G-02 Tasks & agenda      | FR-022 sampai FR-029; AC-005/006.                                           |
| G-03 GitHub & AI usage   | FR-034 sampai FR-046; AC-007/011/012.                                       |
| G-04 AI chat             | FR-038 sampai FR-058; SEC-009 sampai SEC-012; AC-008 sampai AC-012.         |
| G-05 Android health      | FR-059 sampai FR-063; IF-008/011; AC-013.                                   |
| G-06 RAM/CPU efficiency  | FR-001 sampai FR-006; NFR-001 sampai NFR-007; AC-001/002/015.               |
| G-07 Privacy/control     | FR-019/028/036/048/064/066; SEC-001 sampai SEC-014; AC-006/007/008/009/010. |

## 12. Asumsi, Batasan, dan Open Issues

### 12.1 Asumsi implementasi

- PCC adalah aplikasi single-user di Windows 11.

- SQLite dipakai untuk data lokal, tetapi enkripsi DB harus diputuskan sebelum rilis yang memuat data sensitif.

- Tauri 2/Rust/Svelte adalah baseline kandidat; proof-of-concept harus membuktikan lifecycle tray, WebView, updater, dan memory footprint.

- API provider bisa berubah; connector harus mengisolasi perubahan API.

- AI provider menerima hanya data yang dipilih dan disetujui pengguna.

### 12.2 Open issues

| **ID** | **Isu**                                                 | **Keputusan yang diperlukan**                                                             |
|--------|---------------------------------------------------------|-------------------------------------------------------------------------------------------|
| OI-01  | CPU, VRAM, dan kapasitas storage laptop belum tercatat. | Catat spesifikasi sebelum performance benchmark.                                          |
| OI-02  | Pilihan enkripsi SQLite/field encryption.               | Pilih pendekatan dan model key management.                                                |
| OI-03  | Android pairing/sync.                                   | Pilih LAN-first, relay cloud, atau keduanya; tentukan threat model.                       |
| OI-04  | Model/provider AI awal.                                 | Pilih provider API prioritas, model, streaming, dan cost controls.                        |
| OI-05  | Subscription sign-in untuk LLM.                         | Evaluasi hanya dokumentasi resmi dan ketentuan provider; tanpa cookie/session extraction. |
| OI-06  | Bank/e-wallet target.                                   | Daftar provider, API availability, dan format statement/CSV.                              |
| OI-07  | Social platforms.                                       | Platform serta endpoint insight/read yang benar-benar dibutuhkan.                         |
| OI-08  | Minimum Android version.                                | Tentukan setelah target device/Health Connect compatibility diverifikasi.                 |
| OI-09  | Final memory budget.                                    | Lakukan baseline measurement pada Windows target lalu tetapkan performance gate final.    |

### 12.3 Perubahan requirement

Setiap perubahan harus mencatat ID requirement, alasan, dampak pada data/security/performance, fase, dan acceptance test. Integrasi baru tidak boleh ditambahkan hanya dengan menaruh API key; connector harus memiliki scope review, threat review, dan failure handling.

## Referensi teknis dan sumber eksternal

Referensi di bawah digunakan untuk memvalidasi kemampuan platform dan batasan provider pada tanggal penyusunan. Detail API, versi SDK, scope, kebijakan, dan harga harus diperiksa ulang saat implementasi.

\[S1\] Tauri 2 Architecture. [Buka referensi](https://v2.tauri.app/concept/architecture/) — Dasar Rust + WebView architecture.

\[S2\] Tauri 2 System Tray. [Buka referensi](https://v2.tauri.app/learn/system-tray/) — Lifecycle dan event system tray.

\[S3\] Tauri 2 Autostart Plugin. [Buka referensi](https://v2.tauri.app/plugin/autostart/) — Startup integration Windows.

\[S4\] Microsoft WebView2 Performance Best Practices. [Buka referensi](https://learn.microsoft.com/microsoft-edge/webview2/concepts/performance) — Menghindari instance berlebih dan memonitor penggunaan memori.

\[S5\] Google Calendar API Scopes. [Buka referensi](https://developers.google.com/workspace/calendar/api/auth) — Scope calendar read-only.

\[S6\] Android Health Connect - Track Steps. [Buka referensi](https://developer.android.com/health-and-fitness/health-connect/features/steps) — READ_STEPS dan izin per tipe data.

\[S7\] GitHub REST API Fine-grained Token Permissions. [Buka referensi](https://docs.github.com/en/rest/authentication/permissions-required-for-fine-grained-personal-access-tokens) — Permission endpoint pada fine-grained token.

\[S8\] OpenAI Help - ChatGPT and API Billing. [Buka referensi](https://help-lb.openai.com/en/articles/9039756-managing-billing-for-chatgpt-and-the-api-platform) — Perbedaan billing subscription ChatGPT dan API.

Akhir dokumen SRS

