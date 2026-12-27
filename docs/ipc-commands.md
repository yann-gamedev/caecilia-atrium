# Kontrak Tauri IPC (final)

Status: **final untuk Phase 0–1**. Command Phase 2+ sudah dikunci namanya, tapi DTO-nya boleh diperinci di tugas masing-masing. Semua field JSON memakai `camelCase`. Command yang tidak tercantum di sini tidak boleh dibuat tanpa memperbarui file ini di PR yang sama (ADR-009).

## 1. Aturan umum

- Argumen command selalu satu objek bernama `input` (kecuali command tanpa argumen). Contoh: `invoke('finance_create_transaction', { input: {...} })`.
- Respons sukses mengembalikan DTO secara langsung. Respons gagal me-reject dengan `AppErrorDTO`.
- Semua input divalidasi ulang di Rust. Validasi di frontend hanya untuk UX.
- Pagination memakai cursor opaque (base64 dari `(sortKey, id)`). `limit` default 50, maksimum 200 untuk UI.
- Tanggal bisnis: `"YYYY-MM-DD"`. Instant: RFC 3339 UTC. Uang: `amountMinor` (integer) + `currencyCode`.

```ts
type AppErrorDTO = {
  code: ErrorCode;          // stabil, UPPER_SNAKE_CASE
  message: string;          // aman ditampilkan, Bahasa Indonesia
  requestId: string;
  retryable: boolean;
  field?: string;           // untuk VALIDATION_FAILED
};

type ErrorCode =
  | 'VALIDATION_FAILED' | 'NOT_FOUND' | 'CONFLICT' | 'CATEGORY_TYPE_MISMATCH'
  | 'CURRENCY_INACTIVE' | 'IN_USE' | 'DB_LOCKED' | 'DB_UNAVAILABLE'
  | 'MIGRATION_CHECKSUM_MISMATCH' | 'SECRET_STORE_UNAVAILABLE'
  | 'BACKUP_FAILED' | 'RESTORE_INTEGRITY_FAILED' | 'EXPORT_FAILED'
  | 'SETTING_NOT_ALLOWED' | 'MODULE_DISABLED' | 'INTERNAL';

type Page<T> = { items: T[]; nextCursor: string | null };
```

## 2. Phase 0 — App, Settings, System

| Command | Input | Output | Catatan |
|---|---|---|---|
| `app_get_info` | — | `{ version, dbSchemaVersion, dataDir: string /* tampilan saja */ }` | |
| `app_get_status` | — | `{ db: 'ok'\|'locked'\|'error', modules: ModuleStatusDTO[] }` | Untuk banner error dan status |
| `settings_get` | — | `SettingsDTO` | |
| `settings_update` | `Partial<SettingsDTO>` | `SettingsDTO` | Key di luar allowlist → `SETTING_NOT_ALLOWED` |
| `system_set_autostart` | `{ enabled: boolean }` | `{ enabled }` | Memakai tauri-plugin-autostart |
| `system_quit` | — | — | Keluar penuh, tray juga ditutup |

```ts
type SettingsDTO = {
  theme: 'system' | 'light' | 'dark';      // default 'system'
  autostart: boolean;                      // default false
  startMinimizedToTray: boolean;          // default true
  closeToTray: boolean;                    // default true
  defaultCurrencyCode: string;             // default 'IDR'
  timezone: string;                        // default 'Asia/Jakarta'
  weekStartsOn: 1 | 7;                     // 1 = Senin (default)
  modules: Record<ModuleKey, boolean>;     // finance, tasks, accounts aktif default
  notificationsShowContent: boolean;       // default false (IF-003)
};
type ModuleKey = 'finance'|'tasks'|'calendar'|'accounts'|'developer'|'aiUsage'|'assistant'|'health';
type ModuleStatusDTO = { key: ModuleKey; enabled: boolean; state: 'ok'|'needsAuth'|'offline'|'error'|'unsupported'; lastSyncAt: string|null };
```

## 3. Phase 1 — Finance

| Command | Input | Output |
|---|---|---|
| `finance_list_currencies` | — | `CurrencyDTO[]` |
| `finance_list_accounts` | `{ includeArchived?: boolean }` | `AccountDTO[]` (+ `balanceMinor` terhitung) |
| `finance_create_account` | `AccountInput` | `AccountDTO` |
| `finance_update_account` | `{ id } & AccountInput` | `AccountDTO` |
| `finance_archive_account` | `{ id, archived: boolean }` | `AccountDTO` |
| `finance_list_categories` | `{ type?: TxType, includeInactive?: boolean }` | `CategoryDTO[]` |
| `finance_create_category` | `CategoryInput` | `CategoryDTO` |
| `finance_update_category` | `{ id } & CategoryInput` | `CategoryDTO` |
| `finance_set_category_active` | `{ id, active: boolean }` | `CategoryDTO` |
| `finance_list_transactions` | `TransactionFilter` | `Page<TransactionDTO>` |
| `finance_get_transaction` | `{ id }` | `TransactionDTO` |
| `finance_create_transaction` | `TransactionInput` | `TransactionDTO` |
| `finance_update_transaction` | `{ id } & TransactionInput` | `TransactionDTO` |
| `finance_delete_transaction` | `{ id }` | `{ deleted: true }` |
| `finance_get_summary` | `{ dateFrom, dateTo, currencyCode }` | `SummaryDTO` |
| `finance_get_spending_by_category` | `{ dateFrom, dateTo, currencyCode }` | `CategorySpendDTO[]` |
| `finance_get_daily_series` | `{ dateFrom, dateTo, currencyCode, type: TxType }` | `{ date, totalMinor }[]` (hari tanpa transaksi diisi 0) |
| `finance_list_budgets` | `{ activeOnly?: boolean }` | `BudgetDTO[]` |
| `finance_create_budget` | `BudgetInput` | `BudgetDTO` |
| `finance_update_budget` | `{ id } & BudgetInput` | `BudgetDTO` |
| `finance_delete_budget` | `{ id }` | `{ deleted: true }` |
| `finance_get_budget_status` | `{ asOfDate, currencyCode? }` | `BudgetStatusDTO[]` |
| `finance_import_csv_preview` | `{ fileName, csvText, mapping: CsvMapping, financialAccountId }` | `ImportPreviewDTO` (T-176) |
| `finance_import_csv_commit` | `{ batchId, skipRowIndexes: number[] }` | `ImportBatchDTO` |

```ts
type TxType = 'income' | 'expense';
type CurrencyDTO = { currencyCode: string; minorUnitExponent: number; displayName: string; isActive: boolean };
type AccountInput = { name: string; accountType: 'cash'|'manual_bank'|'manual_ewallet'|'manual_savings'|'other';
  currencyCode: string; openingBalanceMinor: number; openingBalanceDate: string; notes?: string|null };
type AccountDTO = AccountInput & { id: string; isArchived: boolean; balanceMinor: number; createdAt: string; updatedAt: string };
type CategoryInput = { name: string; categoryType: TxType; parentId?: string|null; colorHex?: string|null; iconKey?: string|null; sortOrder?: number };
type CategoryDTO = Required<CategoryInput> & { id: string; isActive: boolean };
type TransactionInput = { transactionType: TxType; amountMinor: number; currencyCode: string; transactionDate: string;
  categoryId: string; financialAccountId: string; note?: string|null };
type TransactionDTO = TransactionInput & { id: string; sourceKind: 'manual'|'csv_import'|'provider';
  categoryName: string; accountName: string; createdAt: string; updatedAt: string };
type TransactionFilter = { dateFrom?: string; dateTo?: string; type?: TxType; categoryId?: string;
  financialAccountId?: string; search?: string /* cari di note, diproses di Rust */; cursor?: string; limit?: number };
type SummaryDTO = { currencyCode: string; dateFrom: string; dateTo: string; incomeMinor: number; expenseMinor: number; netMinor: number;
  previousPeriod: { incomeMinor: number; expenseMinor: number } };  // periode sebelumnya dengan panjang yang sama
type CategorySpendDTO = { categoryId: string; categoryName: string; colorHex: string|null; totalMinor: number; share: number /* 0..1, untuk tampilan saja */ };
type BudgetInput = { name: string; periodType: 'weekly'|'monthly'|'custom'; startDate: string; endDate: string;
  amountMinor: number; currencyCode: string; categoryId?: string|null };
type BudgetDTO = BudgetInput & { id: string; isActive: boolean };
type BudgetStatusDTO = { budget: BudgetDTO; spentMinor: number; remainingMinor: number /* boleh negatif */; state: 'ok'|'warning'|'over' };
```

Aturan service Finance (dari `database-design.md` §6.1):
- `amountMinor > 0`. Arah uang ditentukan oleh `transactionType`.
- `category.categoryType` harus sama dengan `transactionType`. Jika tidak, `CATEGORY_TYPE_MISMATCH`.
- `currencyCode` transaksi harus sama dengan mata uang akun dan harus aktif.
- Hapus kategori atau akun yang masih dipakai → `IN_USE`. Arsipkan atau nonaktifkan saja.
- Budget `state`: `warning` jika spent ≥ 80%, `over` jika spent > amount.
- Ringkasan beda mata uang tidak pernah dijumlahkan.

## 4. Phase 1 — Tasks

| Command | Input | Output |
|---|---|---|
| `tasks_list` | `TaskFilter` | `Page<TaskDTO>` |
| `tasks_get` | `{ id }` | `TaskDTO` |
| `tasks_upsert` | `TaskInput & { id?: string }` | `TaskDTO` |
| `tasks_set_status` | `{ id, status: TaskStatus }` | `TaskDTO` |
| `tasks_delete` | `{ id }` | `{ deleted: true }` (soft delete) |
| `tasks_list_labels` | — | `LabelDTO[]` |
| `tasks_upsert_label` | `{ id?, name, colorHex? }` | `LabelDTO` |
| `tasks_delete_label` | `{ id }` | `{ deleted: true }` |
| `tasks_set_reminder` | `{ taskId, remindAtUtc: string \| null }` | `TaskDTO` |
| `tasks_get_counts` | — | `{ today, overdue, upcoming, completedThisWeek }` |

```ts
type TaskStatus = 'open'|'in_progress'|'completed'|'cancelled';
type Priority = 'low'|'normal'|'high'|'urgent';
type TaskInput = { title: string; description?: string|null; priority: Priority; dueAtUtc?: string|null; labelIds: string[] };
type TaskDTO = TaskInput & { id: string; status: TaskStatus; labels: LabelDTO[]; completedAt: string|null;
  reminder: { remindAtUtc: string; status: string } | null; createdAt: string; updatedAt: string };
type TaskFilter = { view?: 'inbox'|'today'|'upcoming'|'overdue'|'completed'; status?: TaskStatus[]; priority?: Priority;
  labelId?: string; dueAfter?: string; dueBefore?: string; search?: string; cursor?: string; limit?: number };
type LabelDTO = { id: string; name: string; colorHex: string|null };
```

Aturan: `completed` mengisi `completedAt`; membuka ulang (reopen) mengosongkannya. Reminder dengan status `delivered`/`cancelled` tidak dijalankan ulang. Mengganti waktu reminder membuat reminder `pending` baru.

## 5. Phase 1 — Account Directory

| Command | Input | Output |
|---|---|---|
| `accounts_list` | `{ category?, tag?, search?, cursor?, limit? }` | `Page<ServiceAccountDTO>` |
| `accounts_upsert` | `ServiceAccountInput & { id?: string }` | `ServiceAccountDTO` |
| `accounts_delete` | `{ id }` | `{ deleted: true }` (soft delete) |
| `accounts_list_tags` | — | `string[]` |

```ts
type ServiceAccountInput = { category: 'personal'|'work'|'academic'|'developer'|'social'|'other';
  serviceName: string; username?: string|null; url?: string|null; notes?: string|null; tags: string[] };
type ServiceAccountDTO = ServiceAccountInput & { id: string; createdAt: string; updatedAt: string };
```

Larangan (FR-032): validator menolak field `notes` yang terlihat seperti secret (`VALIDATION_FAILED`, field `notes`). Heuristiknya: string yang memuat `password:`, `pwd=`, `otp`, `sk-`, `ghp_`, `AKIA`, atau token base32/hex panjang ≥ 24 karakter tanpa spasi. UI menampilkan peringatan bahwa direktori ini bukan password manager.

## 6. Phase 1 — Data (export, backup)

| Command | Input | Output |
|---|---|---|
| `data_export_csv` | `{ dataset: 'transactions'\|'tasks', dateFrom?, dateTo? }` | `{ savedPath: string, rows: number }`. Lokasi dipilih user lewat dialog native di sisi Rust |
| `data_backup_create` | — | `{ savedPath, sizeBytes, createdAt }`. Backup terenkripsi lewat online backup API |
| `data_backup_restore` | — | `{ restored: true, requiresRestart: true }`. File dipilih lewat dialog; diverifikasi dulu dengan `PRAGMA integrity_check` pada salinan sementara |
| `data_delete_module` | `{ module: ModuleKey, confirm: string /* harus sama dengan nama modul */ }` | `{ deleted: true }` |

## 7. Event (Rust → frontend)

| Event | Payload | Kapan |
|---|---|---|
| `app://status-changed` | `{ db, modules }` | Status DB atau modul berubah |
| `finance://changed` | `{ entity: 'transaction'\|'budget'\|'account'\|'category' }` | Setelah mutasi. Home melakukan refetch |
| `tasks://changed` | `{}` | Setelah mutasi task |
| `ai://chat` | `ChatEvent` (`api-mcp-spec.md` §4.1) | Phase 2 |

## 8. Phase 2+ (nama dikunci, DTO diperinci di tugasnya)

`calendar_list_events`, `integrations_list`, `integrations_sync_now`, `integrations_disconnect`, `github_get_overview`, `ai_list_providers`, `ai_upsert_provider`, `ai_delete_provider`, `ai_test_provider`, `ai_list_models`, `ai_send_message`, `ai_cancel_request`, `ai_list_conversations`, `ai_delete_conversation`, `ai_usage_get_summary`, `tools_list_permissions`, `tools_set_permission`, `health_get_daily_steps`, `devices_start_pairing`, `devices_list`, `devices_revoke`, `sync_listener_set_enabled`.
