> **Baseline v0.1 (23 Nov 2026), hasil konversi dari PCC_Dokumentasi_v0.1.docx.** Nama produk sekarang **Caecilia Atrium** (dulu "Personal Command Center / PCC"). Jika isi file ini bertentangan dengan `docs/decisions.md` atau `docs/errata.md`, ikuti kedua file itu.

# Bagian III — Database Design

*Logical model, SQLite schema, constraints, indexing, security, and lifecycle*

DESIGN BASELINE • VERSION 0.1 • 23 NOVEMBER 2026

Platform: Windows 11 Desktop + Android Companion • Architecture: Hybrid, local-first, single-user

**Document Control**

| **Item**           | **Value**                                                                   |
|--------------------|-----------------------------------------------------------------------------|
| Document ID        | PCC-DBD-001                                                                 |
| Version / status   | 0.1 / Draft baseline for technical review                                   |
| Parent baseline    | PCC PRD v0.1 and PCC SRS v0.1                                               |
| Database engine    | SQLite 3.37+; encrypted build based on SQLCipher is the preferred candidate |
| Target environment | Windows 11 64-bit; one local user; Android companion sync                   |
| Owner              | Personal Command Center project                                             |

## 1. Tujuan dan Ruang Lingkup

Dokumen ini menetapkan desain penyimpanan PCC agar implementasi Finance, Tasks, Calendar, GitHub, AI Usage, Account Directory, Health, dan integration state konsisten. Database utama berada di laptop. Data eksternal yang disalin ke PCC diperlakukan sebagai cache/snapshot dengan penanda sumber dan waktu sinkronisasi, bukan sebagai sumber kebenaran eksternal.

- Termasuk: model relasional, tabel dan relasi, tipe data, constraint, indeks, strategi transaksi, migrasi, backup, enkripsi, dan retensi.

- Tidak termasuk: kredensial bank, password, OTP seed, refresh token, API key, data mentah kesehatan, maupun konten pesan media sosial.

> **Prinsip desain:** PCC UI dan AI tidak pernah mengakses SQL secara langsung. Semua akses data melewati Rust Domain Services / Repository Layer. MCP tidak diberi akses query SQL bebas.

## 2. Keputusan Arsitektur Data

| **ID**    | **Keputusan**                                                                                     | **Alasan / implikasi**                                                                                |
|-----------|---------------------------------------------------------------------------------------------------|-------------------------------------------------------------------------------------------------------|
| DB-ADR-01 | Satu file database SQLite lokal per profil pengguna.                                              | Operasional ringan; tidak memerlukan database server, service database, atau container.               |
| DB-ADR-02 | SQLite menjadi source of truth untuk data yang dibuat di PCC.                                     | Penggunaan Finance, Tasks, Settings, dan Account Directory tetap berjalan offline.                    |
| DB-ADR-03 | Cache eksternal dipisah dari data lokal.                                                          | Calendar, GitHub, saldo eksternal, dan social metrics menyimpan source, external ID, serta last sync. |
| DB-ADR-04 | Nominal uang disimpan sebagai INTEGER minor units.                                                | Menghindari rounding error floating point; currency code dan exponent menentukan nilai tampilan.      |
| DB-ADR-05 | Tanggal bisnis dan timestamp teknis dipisah.                                                      | Finance menggunakan tanggal kalender lokal; event/sync/audit menggunakan UTC RFC 3339.                |
| DB-ADR-06 | Secret disimpan di OS credential vault, bukan SQLite.                                             | Credential reference boleh berada di DB; secret value tidak.                                          |
| DB-ADR-07 | SQLCipher + kunci database yang dilindungi Windows Credential Manager/DPAPI menjadi pilihan awal. | Enkripsi halaman database dan perlindungan kunci; harus diuji untuk build Windows dan WAL.            |
| DB-ADR-08 | WAL dan satu writer queue di Rust.                                                                | Read dapat berjalan paralel; write diserialisasi agar lock contention mudah dikendalikan.             |
| DB-ADR-09 | UUID dibuat aplikasi sebagai primary key.                                                         | Mudah untuk sinkronisasi, import, dan referensi lintas perangkat; tidak bergantung pada urutan rowid. |
| DB-ADR-10 | Schema migration bernomor dan immutable setelah rilis.                                            | Perubahan skema dapat diuji dan database lama dapat diperbarui terkontrol.                            |

## 3. Konvensi Data

| **Jenis**       | **Representasi**                     | **Aturan**                                                                                                       |
|-----------------|--------------------------------------|------------------------------------------------------------------------------------------------------------------|
| ID              | TEXT UUID                            | Dibuat oleh Rust core; UUID unik per entitas.                                                                    |
| Timestamp       | TEXT RFC 3339 UTC                    | Contoh: 2026-11-23T07:30:00Z. Simpan UTC; konversi zona waktu hanya pada UI.                                     |
| Business date   | TEXT YYYY-MM-DD                      | Dipakai untuk tanggal transaksi dan agregat langkah harian.                                                      |
| Money           | INTEGER amount_minor + currency_code | amount_minor selalu satuan terkecil mata uang; simpan positif dan gunakan transaction_type untuk income/expense. |
| Boolean         | INTEGER 0 / 1                        | Diperkuat dengan CHECK constraint.                                                                               |
| Enum            | TEXT + CHECK                         | Nilai enum eksplisit; jangan menerima status arbitrer.                                                           |
| JSON metadata   | TEXT JSON                            | Hanya untuk konfigurasi non-secret / daftar scope / konteks; tetap divalidasi aplikasi.                          |
| External source | integration_id + external_id         | Kunci unik mencegah duplikasi pada sinkronisasi berulang.                                                        |

## 4. Logical Data Model

Relasi utama disusun berdasarkan domain. Detail fisik dan constraint tersedia pada file PCC_Database_Schema_v0.1.sql.

> FINANCE  
> FinancialAccount 1 --- N Transaction N --- 1 Category  
> Budget N --- 0..1 Category  
> ImportBatch 1 --- N Transaction  
> Integration 1 --- N ExternalAccountSnapshot  
>   
> PRODUCTIVITY  
> Task N --- N TaskLabel (via TaskLabelLink)  
> Task 1 --- N TaskReminder  
> Integration 1 --- N CalendarEvent (read-only cache)  
>   
> INTEGRATIONS & DEVELOPER  
> Integration 1 --- N GitHubRepository 1 --- N GitHubActivityItem  
> Integration 1 --- N SyncRun / SyncCheckpoint  
> ServiceAccount 1 --- N SocialMetricSnapshot (optional)  
>   
> AI  
> AIProviderProfile 1 --- N AIConversation  
> AIConversation 1 --- N AIMessage  
> AIRequest 1 --- 0..1 TokenUsage  
> AIRequest 1 --- N AIToolInvocation  
>   
> DEVICE & HEALTH  
> PairedDevice 1 --- N HealthDailySummary  
> PairedDevice 1 --- N DeviceSyncReceipt

## 5. Physical Schema Inventory

| **Tabel**                                   | **Tujuan**                                    | **Kolom kunci**                                                   | **Aturan desain**                                            |
|---------------------------------------------|-----------------------------------------------|-------------------------------------------------------------------|--------------------------------------------------------------|
| app_settings                                | Konfigurasi aplikasi non-secret               | key, value_json, updated_at                                       | Jangan simpan secret.                                        |
| currencies                                  | Kode mata uang dan minor-unit exponent        | currency_code, minor_unit_exponent                                | Seed IDR; tambahkan mata uang yang diperlukan.               |
| financial_accounts                          | Akun pencatatan lokal                         | account_type, currency_code, opening_balance_minor                | Bukan akun bank yang menyimpan login.                        |
| categories                                  | Kategori income/expense                       | category_type, parent_id, is_active                               | Validasi type kategori terhadap transaksi di service layer.  |
| transactions                                | Transaksi utama lokal/import                  | amount_minor, transaction_date, category_id, financial_account_id | Nominal positif; dedupe menggunakan external ID/fingerprint. |
| budgets                                     | Budget weekly/monthly/custom                  | period_type, start_date, end_date, amount_minor                   | Category NULL = budget total.                                |
| tasks                                       | Todo lokal                                    | status, priority, due_at_utc                                      | Soft delete dengan deleted_at.                               |
| task_labels / task_label_links              | Label task many-to-many                       | task_id, label_id                                                 | Link table tanpa duplikasi.                                  |
| task_reminders                              | Jadwal notifikasi task                        | remind_at_utc, status                                             | Scheduler hanya memproses pending.                           |
| service_accounts / service_account_tags     | Direktori metadata akun                       | category, service_name, username, url, tags                       | Tidak memuat password atau secret.                           |
| integrations                                | Koneksi provider                              | provider_key, auth_state, credential_ref                          | Hanya read_only pada baseline.                               |
| sync_runs / sync_checkpoints                | Riwayat sinkronisasi dan cursor               | status, timestamps, cursor_value                                  | Error disimpan sebagai error_code yang aman.                 |
| calendar_events                             | Cache kalender eksternal                      | external_event_id, event_kind, start/end                          | Unique per integration/calendar/event.                       |
| github_repositories / github_activity_items | Cache metadata GitHub                         | external_repo_id, external_item_id                                | Batasi payload dan simpan metadata yang dibutuhkan.          |
| external_account_snapshots                  | Snapshot saldo eksternal                      | external_account_id, balance_minor, as_of_at                      | Bukan ledger transaksi utama.                                |
| ai_provider_profiles                        | Konfigurasi provider/model                    | provider_key, model_id, credential_ref                            | API key di OS vault.                                         |
| ai_conversations / ai_messages              | Riwayat percakapan opsional                   | retention_mode, message_role, content_text                        | Simpan hanya jika preferensi persist aktif.                  |
| ai_requests / token_usage                   | Metadata request dan token usage              | provider, model, usage_source, cost_micros                        | Pisahkan actual/provider-reported/estimate/unavailable.      |
| provider_usage_snapshots                    | Usage agregat dari laporan provider           | period, quantity, amount_micros                                   | Tidak dicampur dengan request usage PCC.                     |
| ai_tool_invocations                         | Audit pemanggilan tool                        | tool_name, permission_decision, result_status                     | Tidak menyimpan argument/payload mentah secara default.      |
| paired_devices / device_sync_receipts       | Pairing perangkat dan proteksi replay         | public_key_ref, idempotency_key, payload_hash                     | Device token disimpan di secure store.                       |
| health_daily_summaries                      | Agregat langkah harian                        | metric_date, metric_value, source_name                            | Hanya metric steps pada baseline.                            |
| import_batches                              | Preview/commit CSV atau provider import       | total_rows, imported_rows, skipped_rows                           | Simpan label file, bukan path absolut.                       |
| social_metric_snapshots                     | Snapshot metrik sosial masa depan             | metric_key, metric_value, captured_at                             | Hanya metrik resmi yang diberikan API.                       |
| audit_events                                | Audit permission, auth, dan perubahan penting | event_type, outcome, safe_details_json                            | Redact PII/secret dari detail.                               |

## 6. Aturan Domain dan Validasi

### 6.1 Finance

- amount_minor \> 0; arah arus uang ditentukan oleh transaction_type = income atau expense. Transfer antar-akun tidak termasuk MVP dan tidak boleh disamarkan sebagai income/expense.

- Currency transaction harus konsisten dengan kode mata uang yang aktif. Tidak ada konversi kurs otomatis; perbandingan lintas currency harus dipisahkan.

- Category.category_type harus sama dengan transaction_type. Karena validasi melibatkan dua tabel, aturan ditegakkan pada FinanceService dalam satu transaksi DB.

- Unique partial index pada (source_integration_id, source_external_id) dan source_fingerprint mencegah import/sync berulang membuat transaksi ganda.

- Budget period harus memenuhi start_date \<= end_date; overlap budget kategori/tanggal diperiksa di service agar kebijakan overlap dapat diubah tanpa migrasi kompleks.

### 6.2 Tasks dan Calendar

- Status task: open, in_progress, completed, cancelled. Completion mengisi completed_at; reopen mengosongkannya.

- due_at_utc menyimpan instant UTC; UI mengonversi ke zona waktu perangkat yang dipilih. Tanggal reminder tidak boleh dijalankan ulang setelah status delivered/cancelled.

- CalendarEvent mendukung event timed dan all-day. Event all-day memakai start_date/end_date; end_date bersifat exclusive seperti pola kalender provider. Event cloud bersifat cache/read-only.

### 6.3 AI Usage dan Conversation

- TokenUsage.usage_source wajib membedakan provider_actual, provider_reported, local_estimate, dan unavailable. Nilai yang tidak tersedia disimpan NULL, bukan nol.

- cost_micros adalah nilai biaya pada skala 10^-6 dari currency_code. Tarif/model price disimpan terpisah pada metadata harga versi mendatang; cost tidak dihitung ulang diam-diam.

- Conversation retention_mode = ephemeral tidak menulis isi message ke ai_messages; metadata request dapat di-retain sesuai pengaturan privasi.

- Prompt, tool arguments, dan tool results tidak boleh mengandung API key atau refresh token. Audit tool hanya menyimpan metadata aman, bukan raw payload.

### 6.4 Health & Device Sync

- HealthDailySummary unik per device_id + metric_date + metric_name; hanya agregat langkah harian disimpan pada versi awal.

- DeviceSyncReceipt.idempotency_key unik. Pengulangan request dengan key dan hash payload yang sama mengembalikan hasil sebelumnya; key sama dengan payload berbeda menghasilkan conflict.

- Device credential dan private key tidak disimpan di tabel; paired_devices.public_key_ref menunjuk secure store atau key identity yang dikelola OS.

## 7. Indeks dan Pola Query

| **Query utama**              | **Index yang disediakan**                             | **Catatan**                                                     |
|------------------------------|-------------------------------------------------------|-----------------------------------------------------------------|
| Daftar transaksi terbaru     | ix_transactions_date                                  | Pagination dengan (transaction_date, id), hindari OFFSET besar. |
| Spending per kategori        | ix_transactions_category_date                         | Filter tanggal + currency + transaction_type.                   |
| Spending per akun            | ix_transactions_account_date                          | Tidak menggabungkan currency yang berbeda.                      |
| Task menurut status/deadline | ix_tasks_status_due                                   | Filter status terlebih dahulu; urut due_at_utc.                 |
| Upcoming calendar            | ix_calendar_events_start / ix_calendar_events_date    | Timed dan all-day diproses dengan union/service layer.          |
| AI usage per periode         | ix_ai_requests_provider_time, ix_token_usage_recorded | Aggregation dilakukan di background untuk dataset besar.        |
| Health steps time series     | ix_health_metric_date                                 | Range scan tanggal efisien.                                     |
| Sync / audit history         | ix_sync_runs_provider_time, ix_audit_events_time      | Retensi terbatas dan pagination.                                |

### 7.1 Contoh query ringkasan finance

> SELECT transaction_type, currency_code, SUM(amount_minor) AS total_minor  
> FROM transactions  
> WHERE transaction_date BETWEEN :date_from AND :date_to  
> AND currency_code = :currency_code  
> GROUP BY transaction_type, currency_code;

Query harus dipanggil dari FinanceRepository dengan parameter bind. Jangan interpolasi input ke SQL string. Perhitungan net flow dilakukan di service: total income - total expense untuk currency yang sama.

## 8. Concurrency, Kinerja, dan Operasional SQLite

- Aktifkan PRAGMA foreign_keys=ON untuk setiap connection; set busy_timeout; gunakan prepared statements.

- WAL dipakai untuk reader/writer concurrency pada satu mesin. WAL tidak cocok untuk database live di network filesystem atau folder sinkronisasi cloud.

- Satu write queue di Rust mengurutkan mutation transaksi; pembacaan dapat memakai connection pool kecil (misalnya maksimum 3 reader). Jangan membuka pool besar untuk aplikasi satu pengguna.

- Checkpoint WAL saat idle atau melalui kebijakan bawaan yang telah diuji. Tutup read transaction secepat mungkin agar checkpoint tidak tertahan.

- Batas query: paging, maximum row count, max date range pada tool/API, dan output cap. Grafik harus memakai summary query, bukan mengambil seluruh ledger.

> **Penting untuk hybrid sync:** File SQLite tidak disinkronkan langsung melalui Google Drive/OneDrive/network share. Android tidak membuka file DB; Android mengirim payload melalui Sync API. WAL mengandalkan primitive shared-memory pada host yang sama. \[R2\]

## 9. Enkripsi, Credential, dan Backup

| **Area**             | **Spesifikasi**                                                                                                                                            |
|----------------------|------------------------------------------------------------------------------------------------------------------------------------------------------------|
| Database at rest     | Gunakan SQLCipher-compatible SQLite build. Kunci DB dibuat random dengan CSPRNG; jangan hardcode atau simpan di app_settings.                              |
| Key protection       | Wrap/protect DB key melalui Windows Credential Manager atau DPAPI user scope. Secret didekripsi hanya di Rust core saat open DB, bukan dikirim ke WebView. |
| Other credentials    | API key, OAuth refresh token, device bearer token, dan pairing secret disimpan di secure store yang sesuai; DB hanya menyimpan credential_ref.             |
| Backups              | Gunakan SQLite online backup API atau tutup koneksi dan checkpoint dengan prosedur tervalidasi. Backup tetap terenkripsi; uji restore berkala.             |
| Logs / crash reports | Redact credentials, auth code, prompt content, notes, payload Health, dan token. Diagnostics export harus opt-in.                                          |
| Threat limitation    | At-rest encryption tidak mencegah malware atau proses berizin di akun Windows yang sedang aktif membaca data setelah aplikasi membuka kunci.               |

Windows DPAPI melindungi data yang tersimpan dengan keterikatan pada kredensial akun/perangkat sesuai mode yang dipilih \[R4\]. Credential Manager direkomendasikan Microsoft sebagai pilihan utama untuk credential aplikasi Windows \[R5\]. Kecocokan SQLCipher dengan versi Rust SQLite driver harus dibuktikan melalui technical spike sebelum implementasi final.

## 10. Migrasi, Backup, Retensi, dan Penghapusan

- Setiap migrasi mempunyai nomor, nama, checksum, dan applied_at di schema_migrations. Migrasi yang sudah dirilis tidak diedit; perubahan baru menambah migration.

- Sebelum migrasi destructive, buat backup terenkripsi dan verifikasi integrity_check. Bila migrasi gagal, rollback transaksi dan jangan menimpa file database sumber.

- Backup restore dilakukan ke file sementara, diverifikasi, kemudian database aktif diganti secara atomik setelah aplikasi ditutup.

- Penghapusan modul menghapus data terkait dan cache/sync cursor yang sesuai; disconnect integrasi juga menghapus token OS vault dan memberi pilihan menghapus cache.

- Conversation retention dapat diatur per conversation atau global. Default yang disarankan: local persist hanya bila user mengaktifkan save history; metadata usage disimpan tanpa isi prompt.

- Sync run dan audit history menggunakan retensi konfigurabel; baseline default 90 hari untuk log operasional, sementara finance ledger dipertahankan sampai user menghapus/export.

## 11. File Teknis Pendamping

| **File**                      | **Isi**                                                                         | **Status**                           |
|-------------------------------|---------------------------------------------------------------------------------|--------------------------------------|
| PCC_Database_Schema_v0.1.sql  | DDL lengkap 33 tabel, constraint, indeks, seed currency, dan operational notes. | Dibuat dan diuji pada SQLite 3.46.1. |
| PCC_Database_Design_v0.1.docx | Dokumen desain logis/fisik yang sedang dibaca.                                  | Baseline v0.1.                       |
| PCC_API_MCP_Spec_v0.1.docx    | Kontrak interface dan tools MCP.                                                | Baseline v0.1.                       |

## 12. Kriteria Penerimaan Database

| **ID**   | **Kriteria**                                                                                              |
|----------|-----------------------------------------------------------------------------------------------------------|
| DB-AC-01 | Schema dapat dibuat pada versi SQLite target dan seluruh migration berjalan dari database kosong.         |
| DB-AC-02 | Foreign key violations = 0; tipe enum/nominal/date invalid ditolak oleh constraint/service.               |
| DB-AC-03 | 50.000 transaksi sintetis dapat dipakai untuk menguji finance summary, paging, dan filter sesuai NFR SRS. |
| DB-AC-04 | Import/sync ulang dengan external ID sama tidak membuat row transaksi duplikat.                           |
| DB-AC-05 | Token API tidak ditemukan dalam DB, WAL, backup, log, atau frontend bundle dalam plaintext.               |
| DB-AC-06 | Backup dibuat ketika WAL aktif dapat direstore dan lolos integrity_check.                                 |
| DB-AC-07 | App offline tetap dapat membaca/menulis data lokal; external cache menampilkan last_sync_at.              |
| DB-AC-08 | Health sync hanya menyimpan agregat daily steps dan menolak replay/duplicate.                             |

## 13. Keputusan Terbuka

| **ID** | **Pertanyaan**                    | **Keputusan / cara menutup**                                                                            |
|--------|-----------------------------------|---------------------------------------------------------------------------------------------------------|
| OD-01  | SQLCipher + Rust DB driver final? | Buat build spike SQLCipher pada Windows x64 dan ukur startup, RAM, throughput, backup, serta migration. |
| OD-02  | Pool DB?                          | Mulai dengan satu writer + maksimal 2–3 reader; ukur contention.                                        |
| OD-03  | Retensi AI conversation?          | Tentukan default, opsi ephemeral/persist, dan durasi metadata.                                          |
| OD-04  | Apakah butuh FX multi-currency?   | Tidak pada v0.1; tambah currency rates hanya bila pengguna menyetujuinya.                               |
| OD-05  | Cloud relay Android?              | Tidak untuk MVP; evaluasi kebutuhan akses lintas jaringan dan threat model terpisah.                    |

## Lampiran A. Referensi Teknis

\[R1\] SQLite CREATE TABLE and constraints. <https://sqlite.org/lang_createtable.html> (referensi constraint, primary key, foreign key, dan STRICT)

\[R2\] SQLite Write-Ahead Logging. <https://www.sqlite.org/wal.html> (WAL concurrency, checkpoint, dan batas network filesystem)

\[R3\] SQLite STRICT Tables. <https://www.sqlite.org/stricttables.html> (strict typing; tersedia mulai SQLite 3.37)

\[R4\] Microsoft CryptProtectData (DPAPI). <https://learn.microsoft.com/en-us/windows/win32/api/dpapi/nf-dpapi-cryptprotectdata> (proteksi data lokal dengan user/machine credential)

\[R5\] Microsoft Handling Passwords. <https://learn.microsoft.com/en-us/windows/win32/SecBP/handling-passwords> (urutan rekomendasi Credential Manager/DPAPI)

\[R6\] SQLx SQLite driver documentation. <https://docs.rs/sqlx/latest/sqlx/sqlite/> (kompatibilitas driver; final binding perlu dibuktikan bersama SQLCipher)

Dokumen ini adalah baseline desain; skema SQL pendamping merupakan kontrak implementasi awal. Perubahan skema harus melalui migration dan pembaruan versi dokumen.

