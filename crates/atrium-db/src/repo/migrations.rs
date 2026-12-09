//! SQL untuk runner migrasi. Semua nilai metadata memakai bind parameter.

use rusqlite::{Connection, OptionalExtension, Result, Transaction, params};

/// DDL `schema_migrations`, identik dengan definisi di `0001_init.sql`.
const CREATE_SCHEMA_MIGRATIONS: &str = "CREATE TABLE IF NOT EXISTS schema_migrations (
    version         INTEGER PRIMARY KEY,
    name            TEXT NOT NULL,
    checksum        TEXT NOT NULL,
    applied_at      TEXT NOT NULL
) STRICT";

/// Baris `schema_migrations` yang sudah tercatat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct AppliedRow {
    pub(crate) version: i64,
    pub(crate) name: String,
    pub(crate) checksum: String,
    pub(crate) applied_at: String,
}

pub(crate) fn ensure_table(transaction: &Transaction<'_>) -> Result<()> {
    transaction.execute(CREATE_SCHEMA_MIGRATIONS, [])?;
    Ok(())
}

pub(crate) fn is_applied(transaction: &Transaction<'_>, version: i64) -> Result<bool> {
    transaction
        .query_row(
            "SELECT 1 FROM schema_migrations WHERE version = ?1",
            [version],
            |_| Ok(()),
        )
        .optional()
        .map(|row| row.is_some())
}

/// Jalankan isi file migrasi tepercaya yang di-embed saat kompilasi.
pub(crate) fn apply_script(transaction: &Transaction<'_>, sql: &str) -> Result<()> {
    transaction.execute_batch(sql)
}

pub(crate) fn record(
    transaction: &Transaction<'_>,
    version: i64,
    name: &str,
    checksum: &str,
    applied_at: &str,
) -> Result<()> {
    transaction.execute(
        "INSERT INTO schema_migrations (version, name, checksum, applied_at) VALUES (?1, ?2, ?3, ?4)",
        params![version, name, checksum, applied_at],
    )?;
    Ok(())
}

pub(crate) fn applied(connection: &Connection) -> Result<Vec<AppliedRow>> {
    let mut statement = connection.prepare(
        "SELECT version, name, checksum, applied_at FROM schema_migrations ORDER BY version",
    )?;
    let rows = statement.query_map([], |row| {
        Ok(AppliedRow {
            version: row.get(0)?,
            name: row.get(1)?,
            checksum: row.get(2)?,
            applied_at: row.get(3)?,
        })
    })?;
    rows.collect()
}

#[cfg(test)]
pub(crate) mod test_support {
    //! Query inspeksi skema khusus test.

    use rusqlite::{Connection, Result};

    pub(crate) const CREATE_PROBE_TABLE: &str = "CREATE TABLE a (id INTEGER PRIMARY KEY) STRICT;";
    pub(crate) const BROKEN_MIGRATION: &str =
        "CREATE TABLE b (id INTEGER PRIMARY KEY) STRICT; INSERT INTO missing VALUES (1);";

    pub(crate) fn user_table_count(connection: &Connection) -> Result<i64> {
        connection.query_row(
            "SELECT count(*) FROM sqlite_schema WHERE type = 'table' AND name NOT LIKE 'sqlite_%'",
            [],
            |row| row.get(0),
        )
    }

    pub(crate) fn foreign_key_violations(connection: &Connection) -> Result<usize> {
        let mut statement = connection.prepare("PRAGMA foreign_key_check")?;
        let mut rows = statement.query([])?;
        let mut count = 0;
        while rows.next()?.is_some() {
            count += 1;
        }
        Ok(count)
    }

    pub(crate) fn columns(
        connection: &Connection,
        table: &str,
    ) -> Result<Vec<(String, String, bool, bool)>> {
        let mut statement = connection.prepare(
            "SELECT name, type, \"notnull\", pk FROM pragma_table_info(?1) ORDER BY cid",
        )?;
        let rows = statement.query_map([table], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get::<_, i64>(3)? > 0,
            ))
        })?;
        rows.collect()
    }

    pub(crate) fn is_strict(connection: &Connection, table: &str) -> Result<bool> {
        connection.query_row(
            "SELECT strict FROM pragma_table_list WHERE schema = 'main' AND name = ?1",
            [table],
            |row| row.get(0),
        )
    }

    pub(crate) fn execute_script(connection: &Connection, sql: &str) -> Result<()> {
        connection.execute_batch(sql)
    }
}
