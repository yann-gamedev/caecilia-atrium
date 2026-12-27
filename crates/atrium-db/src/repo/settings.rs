//! SQL tabel `app_settings` dan implementasi [`SettingsRepo`] untuk [`Db`].

use std::collections::HashMap;

use atrium_core::{error::AppError, settings::SettingsRepo};
use rusqlite::{Connection, Result, Transaction, params};
use serde_json::Value;

use crate::{Db, migrate::utc_now};

fn select_all(connection: &Connection) -> Result<Vec<(String, String)>> {
    let mut statement = connection.prepare("SELECT setting_key, value_json FROM app_settings")?;
    let rows = statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
    rows.collect()
}

fn upsert_row(
    transaction: &Transaction<'_>,
    key: &str,
    value_json: &str,
    updated_at: &str,
) -> Result<()> {
    transaction.execute(
        "INSERT INTO app_settings (setting_key, value_json, updated_at) VALUES (?1, ?2, ?3)
         ON CONFLICT (setting_key) DO UPDATE SET
             value_json = excluded.value_json,
             updated_at = excluded.updated_at",
        params![key, value_json, updated_at],
    )?;
    Ok(())
}

impl SettingsRepo for Db {
    async fn get_all(&self) -> Result<HashMap<String, Value>, AppError> {
        let rows = self.read(select_all).await?;
        rows.into_iter()
            .map(|(key, value_json)| {
                let value = serde_json::from_str(&value_json).map_err(|_| {
                    tracing::error!("Nilai app_settings bukan JSON yang valid");
                    AppError::internal()
                })?;
                Ok((key, value))
            })
            .collect()
    }

    async fn upsert(&self, key: String, value: Value) -> Result<(), AppError> {
        let value_json = value.to_string();
        let updated_at = utc_now();
        self.writer()
            .write(move |tx| upsert_row(tx, &key, &value_json, &updated_at))
            .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use atrium_core::error::ErrorCode;
    use atrium_secrets::MemoryStore;
    use serde_json::json;
    use tokio::runtime::{Builder, Runtime};

    type TestResult = std::result::Result<(), Box<dyn std::error::Error>>;

    fn open() -> std::result::Result<(tempfile::TempDir, Db, Runtime), Box<dyn std::error::Error>> {
        let directory = tempfile::tempdir()?;
        let opened = Db::open_at(&directory.path().join("atrium.db"), &MemoryStore::default())?;
        let runtime = Builder::new_current_thread().build()?;
        Ok((directory, opened.db, runtime))
    }

    fn updated_at(connection: &Connection, key: &str) -> Result<String> {
        connection.query_row(
            "SELECT updated_at FROM app_settings WHERE setting_key = ?1",
            [key],
            |row| row.get(0),
        )
    }

    #[test]
    fn new_database_has_no_settings() -> TestResult {
        let (_directory, db, runtime) = open()?;
        assert!(runtime.block_on(db.get_all())?.is_empty());
        Ok(())
    }

    #[test]
    fn upsert_then_get_all_returns_the_same_values() -> TestResult {
        let (_directory, db, runtime) = open()?;
        let values = [
            ("theme", json!("dark")),
            ("timezone", json!("Asia/Jakarta")),
            ("autostart", json!(true)),
            ("week_starts_on", json!(1)),
            ("modules", json!({ "finance": true, "github": false })),
            ("pinned", json!(["tasks", "calendar"])),
            ("nickname", json!("O'Brien; DROP TABLE app_settings; --")),
        ];
        for (key, value) in &values {
            runtime.block_on(db.upsert((*key).to_owned(), value.clone()))?;
        }

        let stored = runtime.block_on(db.get_all())?;
        let expected: HashMap<String, Value> = values
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect();
        assert_eq!(stored, expected);
        Ok(())
    }

    #[test]
    fn upsert_twice_overwrites_value_and_timestamp() -> TestResult {
        let (_directory, db, runtime) = open()?;
        runtime.block_on(db.upsert("theme".to_owned(), json!("light")))?;
        runtime.block_on(db.writer().write(|tx| {
            tx.execute(
                "UPDATE app_settings SET updated_at = '2000-01-01T00:00:00Z'",
                [],
            )
        }))?;
        runtime.block_on(db.upsert("theme".to_owned(), json!("dark")))?;

        let stored = runtime.block_on(db.get_all())?;
        assert_eq!(stored.len(), 1);
        assert_eq!(stored.get("theme"), Some(&json!("dark")));

        let updated = runtime.block_on(db.read(|c| updated_at(c, "theme")))?;
        assert_ne!(updated, "2000-01-01T00:00:00Z");
        updated.parse::<jiff::Timestamp>()?;
        Ok(())
    }

    #[test]
    fn corrupt_stored_json_is_reported_as_internal() -> TestResult {
        let (_directory, db, runtime) = open()?;
        runtime.block_on(
            db.writer()
                .write(|tx| upsert_row(tx, "theme", "{not json", "2026-12-18T00:00:00Z")),
        )?;

        let error = runtime
            .block_on(db.get_all())
            .err()
            .ok_or("JSON rusak harus ditolak")?;
        assert_eq!(error.code(), ErrorCode::Internal);
        Ok(())
    }

    #[test]
    fn settings_service_reads_defaults_then_persisted_changes() -> TestResult {
        use atrium_core::settings::{self, SettingsDTO};

        let (_directory, db, runtime) = open()?;
        assert_eq!(
            runtime.block_on(settings::get(&db))?,
            SettingsDTO::default()
        );

        let changes = serde_json::from_value(json!({
            "theme": "dark",
            "modules": { "calendar": true },
        }))?;
        let updated = runtime.block_on(settings::update(&db, changes))?;
        assert_ne!(updated, SettingsDTO::default());
        assert_eq!(runtime.block_on(settings::get(&db))?, updated);
        Ok(())
    }
}
