-- Caecilia Atrium — migration 0001_init
-- Turunan dari PCC_Database_Schema_v0.1.sql dengan perbaikan v0.2 (lihat docs/errata.md E-07..E-09).
-- Engine: SQLite 3.37+ (STRICT) via rusqlite + bundled-sqlcipher.
-- IDs: UUID string dibuat kode aplikasi. Timestamp: RFC 3339 UTC. Tanggal bisnis: YYYY-MM-DD.
-- Uang: INTEGER minor unit (ISO 4217). JANGAN simpan API key, OAuth token, password, atau device token di sini.
--
-- File ini TIDAK berisi PRAGMA. PRAGMA diset di kode koneksi (crates/atrium-db/src/connection.rs):
--   key (SQLCipher), foreign_keys=ON, journal_mode=WAL, synchronous=NORMAL, busy_timeout=5000, trusted_schema=OFF.
-- Alasan: journal_mode tidak bisa diubah di dalam transaksi migrasi, dan foreign_keys berlaku per koneksi.
-- Runner migrasi mengisi schema_migrations sendiri; file ini tidak meng-insert baris migrasinya.

CREATE TABLE IF NOT EXISTS schema_migrations (
    version         INTEGER PRIMARY KEY,
    name            TEXT NOT NULL,
    checksum        TEXT NOT NULL,   -- SHA-256 hex isi file migrasi; runner menolak start bila berubah
    applied_at      TEXT NOT NULL
) STRICT;

CREATE TABLE IF NOT EXISTS app_settings (
    setting_key     TEXT PRIMARY KEY,
    value_json      TEXT NOT NULL,
    updated_at      TEXT NOT NULL
) STRICT;

CREATE TABLE IF NOT EXISTS currencies (
    currency_code           TEXT PRIMARY KEY CHECK(length(currency_code) = 3),
    minor_unit_exponent     INTEGER NOT NULL CHECK(minor_unit_exponent BETWEEN 0 AND 4),
    display_name            TEXT NOT NULL,
    is_active               INTEGER NOT NULL DEFAULT 1 CHECK(is_active IN (0, 1))
) STRICT;

CREATE TABLE IF NOT EXISTS integrations (
    id                  TEXT PRIMARY KEY,
    provider_key        TEXT NOT NULL,
    display_name        TEXT NOT NULL,
    enabled             INTEGER NOT NULL DEFAULT 0 CHECK(enabled IN (0, 1)),
    auth_state          TEXT NOT NULL DEFAULT 'not_connected'
                        CHECK(auth_state IN ('not_connected','connected','needs_reauth','revoked','error')),
    access_mode         TEXT NOT NULL DEFAULT 'read_only' CHECK(access_mode = 'read_only'),
    scopes_json         TEXT NOT NULL DEFAULT '[]',
    credential_ref      TEXT,
    last_auth_at        TEXT,
    last_sync_at        TEXT,
    sync_status         TEXT NOT NULL DEFAULT 'never'
                        CHECK(sync_status IN ('never','queued','running','success','partial','offline','error')),
    created_at          TEXT NOT NULL,
    updated_at          TEXT NOT NULL,
    UNIQUE(provider_key)
) STRICT;

CREATE TABLE IF NOT EXISTS financial_accounts (
    id                      TEXT PRIMARY KEY,
    name                    TEXT NOT NULL,
    account_type            TEXT NOT NULL
                            CHECK(account_type IN ('cash','manual_bank','manual_ewallet','manual_savings','other')),
    currency_code           TEXT NOT NULL REFERENCES currencies(currency_code) ON UPDATE RESTRICT ON DELETE RESTRICT,
    opening_balance_minor   INTEGER NOT NULL DEFAULT 0,
    opening_balance_date    TEXT NOT NULL,
    notes                   TEXT,
    is_archived             INTEGER NOT NULL DEFAULT 0 CHECK(is_archived IN (0, 1)),
    created_at              TEXT NOT NULL,
    updated_at              TEXT NOT NULL
) STRICT;

CREATE TABLE IF NOT EXISTS categories (
    id              TEXT PRIMARY KEY,
    name            TEXT NOT NULL,
    category_type   TEXT NOT NULL CHECK(category_type IN ('income','expense')),
    parent_id       TEXT REFERENCES categories(id) ON UPDATE RESTRICT ON DELETE SET NULL,
    color_hex       TEXT,
    icon_key        TEXT,
    is_active       INTEGER NOT NULL DEFAULT 1 CHECK(is_active IN (0, 1)),
    sort_order      INTEGER NOT NULL DEFAULT 0,
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL,
    UNIQUE(name, category_type)
) STRICT;

CREATE TABLE IF NOT EXISTS import_batches (
    id                  TEXT PRIMARY KEY,
    source_kind         TEXT NOT NULL CHECK(source_kind IN ('csv','provider')),
    integration_id      TEXT REFERENCES integrations(id) ON UPDATE RESTRICT ON DELETE SET NULL,
    source_label        TEXT,
    file_name           TEXT,
    total_rows          INTEGER NOT NULL DEFAULT 0 CHECK(total_rows >= 0),
    imported_rows       INTEGER NOT NULL DEFAULT 0 CHECK(imported_rows >= 0),
    skipped_rows        INTEGER NOT NULL DEFAULT 0 CHECK(skipped_rows >= 0),
    status              TEXT NOT NULL CHECK(status IN ('preview','committed','cancelled','failed')),
    started_at          TEXT NOT NULL,
    finished_at         TEXT,
    error_code          TEXT
) STRICT;

CREATE TABLE IF NOT EXISTS transactions (
    id                      TEXT PRIMARY KEY,
    transaction_type        TEXT NOT NULL CHECK(transaction_type IN ('income','expense')),
    amount_minor            INTEGER NOT NULL CHECK(amount_minor > 0),
    currency_code           TEXT NOT NULL REFERENCES currencies(currency_code) ON UPDATE RESTRICT ON DELETE RESTRICT,
    transaction_date        TEXT NOT NULL CHECK(length(transaction_date) = 10),
    category_id             TEXT NOT NULL REFERENCES categories(id) ON UPDATE RESTRICT ON DELETE RESTRICT,
    financial_account_id    TEXT NOT NULL REFERENCES financial_accounts(id) ON UPDATE RESTRICT ON DELETE RESTRICT,
    note                    TEXT,
    source_kind             TEXT NOT NULL DEFAULT 'manual' CHECK(source_kind IN ('manual','csv_import','provider')),
    source_integration_id   TEXT REFERENCES integrations(id) ON UPDATE RESTRICT ON DELETE SET NULL,
    source_external_id      TEXT,
    source_fingerprint      TEXT,
    import_batch_id         TEXT REFERENCES import_batches(id) ON UPDATE RESTRICT ON DELETE SET NULL,
    created_at              TEXT NOT NULL,
    updated_at              TEXT NOT NULL,
    CHECK((source_kind = 'manual' AND source_integration_id IS NULL) OR source_kind <> 'manual')
) STRICT;

CREATE UNIQUE INDEX IF NOT EXISTS ux_transactions_external_id
    ON transactions(source_integration_id, source_external_id)
    WHERE source_integration_id IS NOT NULL AND source_external_id IS NOT NULL;
-- Provider sync: fingerprint unik per integrasi (upsert idempotent).
CREATE UNIQUE INDEX IF NOT EXISTS ux_transactions_provider_fingerprint
    ON transactions(source_integration_id, source_fingerprint)
    WHERE source_kind = 'provider' AND source_integration_id IS NOT NULL AND source_fingerprint IS NOT NULL;
-- CSV import: fingerprint TIDAK unik (dua transaksi identik bisa sah, mis. dua kopi di hari yang sama).
-- Index ini dipakai FinanceService saat preview untuk MENANDAI kemungkinan duplikat (FR-021); user yang memutuskan.
CREATE INDEX IF NOT EXISTS ix_transactions_csv_fingerprint
    ON transactions(source_fingerprint)
    WHERE source_kind = 'csv_import' AND source_fingerprint IS NOT NULL;
CREATE INDEX IF NOT EXISTS ix_transactions_date ON transactions(transaction_date DESC);
CREATE INDEX IF NOT EXISTS ix_transactions_category_date ON transactions(category_id, transaction_date DESC);
CREATE INDEX IF NOT EXISTS ix_transactions_account_date ON transactions(financial_account_id, transaction_date DESC);
CREATE INDEX IF NOT EXISTS ix_transactions_type_date ON transactions(transaction_type, transaction_date DESC);

CREATE TABLE IF NOT EXISTS budgets (
    id                  TEXT PRIMARY KEY,
    name                TEXT NOT NULL,
    period_type         TEXT NOT NULL CHECK(period_type IN ('weekly','monthly','custom')),
    start_date          TEXT NOT NULL CHECK(length(start_date) = 10),
    end_date            TEXT NOT NULL CHECK(length(end_date) = 10),
    amount_minor        INTEGER NOT NULL CHECK(amount_minor > 0),
    currency_code       TEXT NOT NULL REFERENCES currencies(currency_code) ON UPDATE RESTRICT ON DELETE RESTRICT,
    category_id         TEXT REFERENCES categories(id) ON UPDATE RESTRICT ON DELETE RESTRICT,
    is_active           INTEGER NOT NULL DEFAULT 1 CHECK(is_active IN (0, 1)),
    created_at          TEXT NOT NULL,
    updated_at          TEXT NOT NULL,
    CHECK(start_date <= end_date)
) STRICT;
CREATE INDEX IF NOT EXISTS ix_budgets_period ON budgets(start_date, end_date, is_active);
CREATE INDEX IF NOT EXISTS ix_budgets_category_period ON budgets(category_id, start_date, end_date);

CREATE TABLE IF NOT EXISTS tasks (
    id              TEXT PRIMARY KEY,
    title           TEXT NOT NULL CHECK(length(trim(title)) > 0),
    description     TEXT,
    status          TEXT NOT NULL DEFAULT 'open'
                    CHECK(status IN ('open','in_progress','completed','cancelled')),
    priority        TEXT NOT NULL DEFAULT 'normal'
                    CHECK(priority IN ('low','normal','high','urgent')),
    due_at_utc      TEXT,
    completed_at    TEXT,
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL,
    deleted_at      TEXT
) STRICT;
CREATE INDEX IF NOT EXISTS ix_tasks_status_due ON tasks(status, due_at_utc);
CREATE INDEX IF NOT EXISTS ix_tasks_priority_due ON tasks(priority, due_at_utc);

CREATE TABLE IF NOT EXISTS task_labels (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL UNIQUE,
    color_hex   TEXT,
    created_at  TEXT NOT NULL
) STRICT;

CREATE TABLE IF NOT EXISTS task_label_links (
    task_id     TEXT NOT NULL REFERENCES tasks(id) ON UPDATE RESTRICT ON DELETE CASCADE,
    label_id    TEXT NOT NULL REFERENCES task_labels(id) ON UPDATE RESTRICT ON DELETE CASCADE,
    PRIMARY KEY(task_id, label_id)
) STRICT, WITHOUT ROWID;

CREATE TABLE IF NOT EXISTS task_reminders (
    id              TEXT PRIMARY KEY,
    task_id         TEXT NOT NULL REFERENCES tasks(id) ON UPDATE RESTRICT ON DELETE CASCADE,
    remind_at_utc   TEXT NOT NULL,
    channel         TEXT NOT NULL DEFAULT 'native' CHECK(channel IN ('native')),
    status          TEXT NOT NULL DEFAULT 'pending' CHECK(status IN ('pending','delivered','snoozed','cancelled','failed')),
    delivered_at    TEXT,
    created_at      TEXT NOT NULL
) STRICT;
CREATE INDEX IF NOT EXISTS ix_task_reminders_due ON task_reminders(status, remind_at_utc);

CREATE TABLE IF NOT EXISTS service_accounts (
    id              TEXT PRIMARY KEY,
    category        TEXT NOT NULL CHECK(category IN ('personal','work','academic','developer','social','other')),
    service_name    TEXT NOT NULL,
    username        TEXT,
    url             TEXT,
    notes           TEXT,
    created_at      TEXT NOT NULL,
    updated_at      TEXT NOT NULL,
    deleted_at      TEXT
) STRICT;
CREATE INDEX IF NOT EXISTS ix_service_accounts_category ON service_accounts(category, service_name);

CREATE TABLE IF NOT EXISTS service_account_tags (
    service_account_id TEXT NOT NULL REFERENCES service_accounts(id) ON UPDATE RESTRICT ON DELETE CASCADE,
    tag                TEXT NOT NULL,
    PRIMARY KEY(service_account_id, tag)
) STRICT, WITHOUT ROWID;

CREATE TABLE IF NOT EXISTS calendar_events (
    id                  TEXT PRIMARY KEY,
    integration_id      TEXT NOT NULL REFERENCES integrations(id) ON UPDATE RESTRICT ON DELETE CASCADE,
    external_calendar_id TEXT NOT NULL DEFAULT 'primary',
    external_event_id   TEXT NOT NULL,
    title               TEXT NOT NULL,
    description         TEXT,
    event_kind          TEXT NOT NULL CHECK(event_kind IN ('timed','all_day')),
    start_at_utc        TEXT,
    end_at_utc          TEXT,
    start_date          TEXT,
    end_date            TEXT,
    timezone_name       TEXT,
    is_cancelled        INTEGER NOT NULL DEFAULT 0 CHECK(is_cancelled IN (0, 1)),
    source_updated_at   TEXT,
    last_synced_at      TEXT NOT NULL,
    CHECK(
        (event_kind = 'timed' AND start_at_utc IS NOT NULL AND end_at_utc IS NOT NULL AND start_at_utc < end_at_utc)
        OR
        (event_kind = 'all_day' AND start_date IS NOT NULL AND end_date IS NOT NULL AND start_date < end_date)
    ),
    UNIQUE(integration_id, external_calendar_id, external_event_id)
) STRICT;
CREATE INDEX IF NOT EXISTS ix_calendar_events_start ON calendar_events(start_at_utc, is_cancelled);
CREATE INDEX IF NOT EXISTS ix_calendar_events_date ON calendar_events(start_date, is_cancelled);

CREATE TABLE IF NOT EXISTS github_repositories (
    id                  TEXT PRIMARY KEY,
    integration_id      TEXT NOT NULL REFERENCES integrations(id) ON UPDATE RESTRICT ON DELETE CASCADE,
    external_repo_id    TEXT NOT NULL,
    full_name           TEXT NOT NULL,
    owner_login         TEXT,
    repo_name           TEXT,
    html_url            TEXT,
    is_private          INTEGER CHECK(is_private IN (0, 1)),
    default_branch      TEXT,
    pushed_at           TEXT,
    last_synced_at      TEXT NOT NULL,
    UNIQUE(integration_id, external_repo_id)
) STRICT;
CREATE INDEX IF NOT EXISTS ix_github_repositories_name ON github_repositories(full_name);

CREATE TABLE IF NOT EXISTS github_activity_items (
    id                  TEXT PRIMARY KEY,
    integration_id      TEXT NOT NULL REFERENCES integrations(id) ON UPDATE RESTRICT ON DELETE CASCADE,
    repository_id       TEXT REFERENCES github_repositories(id) ON UPDATE RESTRICT ON DELETE SET NULL,
    external_item_id    TEXT NOT NULL,
    item_type           TEXT NOT NULL CHECK(item_type IN ('commit','issue','pull_request','release','other')),
    title               TEXT,
    state               TEXT,
    actor_login         TEXT,
    occurred_at         TEXT,
    html_url            TEXT,
    last_synced_at      TEXT NOT NULL,
    UNIQUE(integration_id, external_item_id, item_type)
) STRICT;
CREATE INDEX IF NOT EXISTS ix_github_activity_time ON github_activity_items(occurred_at DESC);

CREATE TABLE IF NOT EXISTS external_account_snapshots (
    id                      TEXT PRIMARY KEY,
    integration_id          TEXT NOT NULL REFERENCES integrations(id) ON UPDATE RESTRICT ON DELETE CASCADE,
    external_account_id     TEXT NOT NULL,
    account_label           TEXT,
    account_type            TEXT,
    balance_minor           INTEGER NOT NULL,
    currency_code           TEXT NOT NULL REFERENCES currencies(currency_code) ON UPDATE RESTRICT ON DELETE RESTRICT,
    as_of_at                TEXT,
    fetched_at              TEXT NOT NULL,
    UNIQUE(integration_id, external_account_id, fetched_at)
) STRICT;
CREATE INDEX IF NOT EXISTS ix_external_balance_latest ON external_account_snapshots(integration_id, external_account_id, fetched_at DESC);

CREATE TABLE IF NOT EXISTS ai_provider_profiles (
    id                  TEXT PRIMARY KEY,
    provider_key        TEXT NOT NULL,
    display_name        TEXT NOT NULL,
    model_id            TEXT NOT NULL,
    endpoint_kind       TEXT NOT NULL CHECK(endpoint_kind IN ('official_api','official_oauth')),
    auth_mode           TEXT NOT NULL CHECK(auth_mode IN ('api_key','official_oauth')),
    credential_ref      TEXT,
    custom_base_url     TEXT,
    is_enabled          INTEGER NOT NULL DEFAULT 0 CHECK(is_enabled IN (0, 1)),
    is_default          INTEGER NOT NULL DEFAULT 0 CHECK(is_default IN (0, 1)),
    created_at          TEXT NOT NULL,
    updated_at          TEXT NOT NULL
) STRICT;
CREATE INDEX IF NOT EXISTS ix_ai_profiles_enabled ON ai_provider_profiles(is_enabled, is_default);

CREATE TABLE IF NOT EXISTS ai_conversations (
    id                  TEXT PRIMARY KEY,
    title               TEXT,
    provider_profile_id TEXT REFERENCES ai_provider_profiles(id) ON UPDATE RESTRICT ON DELETE SET NULL,
    retention_mode      TEXT NOT NULL DEFAULT 'persist' CHECK(retention_mode IN ('persist','ephemeral')),
    created_at          TEXT NOT NULL,
    updated_at          TEXT NOT NULL,
    deleted_at          TEXT
) STRICT;
CREATE INDEX IF NOT EXISTS ix_ai_conversations_updated ON ai_conversations(updated_at DESC);

CREATE TABLE IF NOT EXISTS ai_messages (
    id              TEXT PRIMARY KEY,
    conversation_id TEXT NOT NULL REFERENCES ai_conversations(id) ON UPDATE RESTRICT ON DELETE CASCADE,
    message_role    TEXT NOT NULL CHECK(message_role IN ('system','user','assistant','tool')),
    content_text    TEXT NOT NULL,
    provider_key    TEXT,
    model_id        TEXT,
    tool_name       TEXT,
    created_at      TEXT NOT NULL
) STRICT;
CREATE INDEX IF NOT EXISTS ix_ai_messages_conversation_time ON ai_messages(conversation_id, created_at);

CREATE TABLE IF NOT EXISTS ai_requests (
    id                      TEXT PRIMARY KEY,
    conversation_id         TEXT REFERENCES ai_conversations(id) ON UPDATE RESTRICT ON DELETE SET NULL,
    provider_profile_id     TEXT REFERENCES ai_provider_profiles(id) ON UPDATE RESTRICT ON DELETE SET NULL,
    provider_key            TEXT NOT NULL,
    model_id                TEXT NOT NULL,
    request_status          TEXT NOT NULL CHECK(request_status IN ('queued','running','succeeded','failed','cancelled')),
    context_domains_json    TEXT NOT NULL DEFAULT '[]',
    prompt_retention        TEXT NOT NULL CHECK(prompt_retention IN ('none','metadata','full')),
    started_at              TEXT NOT NULL,
    completed_at            TEXT,
    latency_ms              INTEGER CHECK(latency_ms IS NULL OR latency_ms >= 0),
    error_code              TEXT
) STRICT;
CREATE INDEX IF NOT EXISTS ix_ai_requests_provider_time ON ai_requests(provider_key, started_at DESC);

CREATE TABLE IF NOT EXISTS token_usage (
    id                      TEXT PRIMARY KEY,
    ai_request_id           TEXT NOT NULL UNIQUE REFERENCES ai_requests(id) ON UPDATE RESTRICT ON DELETE CASCADE,
    input_tokens            INTEGER CHECK(input_tokens IS NULL OR input_tokens >= 0),
    output_tokens           INTEGER CHECK(output_tokens IS NULL OR output_tokens >= 0),
    cached_input_tokens     INTEGER CHECK(cached_input_tokens IS NULL OR cached_input_tokens >= 0),
    reasoning_output_tokens INTEGER CHECK(reasoning_output_tokens IS NULL OR reasoning_output_tokens >= 0),
    usage_source            TEXT NOT NULL CHECK(usage_source IN ('provider_actual','provider_reported','local_estimate','unavailable')),
    cost_micros             INTEGER CHECK(cost_micros IS NULL OR cost_micros >= 0),
    currency_code           TEXT REFERENCES currencies(currency_code) ON UPDATE RESTRICT ON DELETE RESTRICT,
    recorded_at             TEXT NOT NULL
) STRICT;
CREATE INDEX IF NOT EXISTS ix_token_usage_recorded ON token_usage(recorded_at DESC);

CREATE TABLE IF NOT EXISTS provider_usage_snapshots (
    id                  TEXT PRIMARY KEY,
    provider_key        TEXT NOT NULL,
    period_start        TEXT NOT NULL,
    period_end          TEXT NOT NULL,
    usage_kind          TEXT NOT NULL,
    quantity            INTEGER,
    amount_micros       INTEGER,
    currency_code       TEXT REFERENCES currencies(currency_code) ON UPDATE RESTRICT ON DELETE RESTRICT,
    source_kind         TEXT NOT NULL CHECK(source_kind IN ('provider_api','provider_export','manual')),
    fetched_at          TEXT NOT NULL,
    CHECK(period_start <= period_end)
) STRICT;
CREATE INDEX IF NOT EXISTS ix_provider_usage_period ON provider_usage_snapshots(provider_key, period_start, period_end);

CREATE TABLE IF NOT EXISTS ai_tool_invocations (
    id                  TEXT PRIMARY KEY,
    ai_request_id       TEXT REFERENCES ai_requests(id) ON UPDATE RESTRICT ON DELETE SET NULL,
    tool_name           TEXT NOT NULL,
    data_domain         TEXT NOT NULL,
    access_mode         TEXT NOT NULL CHECK(access_mode IN ('read_only','write')),
    permission_decision TEXT NOT NULL CHECK(permission_decision IN ('allowed','denied')),
    result_status       TEXT NOT NULL CHECK(result_status IN ('success','error','timeout','rejected')),
    rows_returned       INTEGER CHECK(rows_returned IS NULL OR rows_returned >= 0),
    duration_ms         INTEGER CHECK(duration_ms IS NULL OR duration_ms >= 0),
    argument_hash       TEXT,
    created_at          TEXT NOT NULL
) STRICT;
CREATE INDEX IF NOT EXISTS ix_tool_invocations_time ON ai_tool_invocations(created_at DESC);

CREATE TABLE IF NOT EXISTS paired_devices (
    id                  TEXT PRIMARY KEY,
    device_name         TEXT NOT NULL,
    platform            TEXT NOT NULL CHECK(platform IN ('android','other')),
    public_key_ref      TEXT NOT NULL,
    certificate_fingerprint TEXT,
    paired_at           TEXT NOT NULL,
    last_seen_at        TEXT,
    is_active           INTEGER NOT NULL DEFAULT 1 CHECK(is_active IN (0, 1)),
    revoked_at          TEXT
) STRICT;

CREATE TABLE IF NOT EXISTS health_daily_summaries (
    id                  TEXT PRIMARY KEY,
    device_id           TEXT NOT NULL REFERENCES paired_devices(id) ON UPDATE RESTRICT ON DELETE CASCADE,
    metric_date         TEXT NOT NULL CHECK(length(metric_date) = 10),
    metric_name         TEXT NOT NULL CHECK(metric_name IN ('steps')),
    metric_value        INTEGER NOT NULL CHECK(metric_value >= 0),
    metric_unit         TEXT NOT NULL CHECK(metric_unit = 'count'),
    source_name         TEXT NOT NULL CHECK(source_name = 'health_connect'),
    timezone_name       TEXT NOT NULL,
    aggregated_at       TEXT,
    synced_at           TEXT NOT NULL,
    UNIQUE(device_id, metric_date, metric_name)
) STRICT;
CREATE INDEX IF NOT EXISTS ix_health_metric_date ON health_daily_summaries(metric_name, metric_date DESC);

CREATE TABLE IF NOT EXISTS device_sync_receipts (
    id                  TEXT PRIMARY KEY,
    device_id           TEXT NOT NULL REFERENCES paired_devices(id) ON UPDATE RESTRICT ON DELETE CASCADE,
    idempotency_key     TEXT NOT NULL UNIQUE,
    payload_type        TEXT NOT NULL CHECK(payload_type IN ('health_daily_steps')),
    payload_hash        TEXT NOT NULL,
    received_at         TEXT NOT NULL,
    processing_status  TEXT NOT NULL CHECK(processing_status IN ('accepted','processed','rejected')),
    error_code          TEXT
) STRICT;
CREATE INDEX IF NOT EXISTS ix_device_receipts_time ON device_sync_receipts(device_id, received_at DESC);

CREATE TABLE IF NOT EXISTS sync_runs (
    id                  TEXT PRIMARY KEY,
    integration_id      TEXT REFERENCES integrations(id) ON UPDATE RESTRICT ON DELETE SET NULL,
    sync_kind           TEXT NOT NULL,
    status              TEXT NOT NULL CHECK(status IN ('queued','running','success','partial','failed','cancelled')),
    started_at          TEXT NOT NULL,
    finished_at         TEXT,
    records_read        INTEGER NOT NULL DEFAULT 0 CHECK(records_read >= 0),
    records_written     INTEGER NOT NULL DEFAULT 0 CHECK(records_written >= 0),
    error_code          TEXT
) STRICT;
CREATE INDEX IF NOT EXISTS ix_sync_runs_provider_time ON sync_runs(integration_id, started_at DESC);

CREATE TABLE IF NOT EXISTS sync_checkpoints (
    integration_id      TEXT NOT NULL REFERENCES integrations(id) ON UPDATE RESTRICT ON DELETE CASCADE,
    checkpoint_key      TEXT NOT NULL,
    cursor_value        TEXT,
    updated_at          TEXT NOT NULL,
    PRIMARY KEY(integration_id, checkpoint_key)
) STRICT, WITHOUT ROWID;

CREATE TABLE IF NOT EXISTS social_metric_snapshots (
    id                  TEXT PRIMARY KEY,
    integration_id      TEXT NOT NULL REFERENCES integrations(id) ON UPDATE RESTRICT ON DELETE CASCADE,
    service_account_id  TEXT REFERENCES service_accounts(id) ON UPDATE RESTRICT ON DELETE SET NULL,
    metric_key          TEXT NOT NULL,
    metric_value        INTEGER NOT NULL,
    metric_unit         TEXT NOT NULL,
    captured_at         TEXT NOT NULL,
    source_updated_at   TEXT
) STRICT;
CREATE INDEX IF NOT EXISTS ix_social_metrics_time ON social_metric_snapshots(integration_id, captured_at DESC);

CREATE TABLE IF NOT EXISTS audit_events (
    id                  TEXT PRIMARY KEY,
    event_type          TEXT NOT NULL,
    target_type         TEXT,
    target_id           TEXT,
    outcome             TEXT NOT NULL CHECK(outcome IN ('success','denied','failure')),
    safe_details_json  TEXT NOT NULL DEFAULT '{}',
    created_at          TEXT NOT NULL
) STRICT;
CREATE INDEX IF NOT EXISTS ix_audit_events_time ON audit_events(created_at DESC);

-- Baseline seed data. Add only currencies actually used by the user.
INSERT OR IGNORE INTO currencies(currency_code, minor_unit_exponent, display_name, is_active)
VALUES ('IDR', 0, 'Indonesian Rupiah', 1), ('USD', 2, 'US Dollar', 1), ('EUR', 2, 'Euro', 1);

-- Catatan operasional:
-- 1. foreign_keys=ON di SETIAP koneksi (writer dan reader).
-- 2. WAL hanya untuk proses di mesin yang sama; jangan taruh DB live di network share / folder sync cloud.
-- 3. Kunci SQLCipher dibuat CSPRNG, disimpan di Windows Credential Manager (crate keyring), tidak pernah ke WebView.
-- 4. Backup pakai SQLite online backup API (rusqlite::backup); jangan copy file .db saja saat WAL aktif.
-- 5. Jangan pernah mengeksekusi SQL dari UI, LLM, MCP client, atau data eksternal. Semua query ada di repository Rust dengan bind parameter.
