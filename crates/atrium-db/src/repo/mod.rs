mod finance;
pub(crate) mod migrations;
mod settings;
#[cfg(test)]
pub(crate) mod writer_test;

use std::time::Duration;

use rusqlite::{Connection, Error, Result, ffi};

/// Terapkan konfigurasi aplikasi pada koneksi SQLCipher yang telah diberi kunci.
///
/// # Errors
/// Mengembalikan error jika konfigurasi gagal atau database tidak dapat memakai WAL.
pub fn configure(connection: &Connection) -> Result<()> {
    connection.busy_timeout(Duration::from_secs(5))?;
    connection.pragma_update(None, "foreign_keys", true)?;
    let journal_mode: String =
        connection.pragma_update_and_check(None, "journal_mode", "WAL", |row| row.get(0))?;
    if !journal_mode.eq_ignore_ascii_case("wal") {
        return Err(Error::SqliteFailure(
            ffi::Error::new(ffi::SQLITE_CANTOPEN),
            Some("Database tidak dapat menggunakan mode WAL".to_owned()),
        ));
    }
    connection.pragma_update(None, "synchronous", "NORMAL")?;
    connection.pragma_update(None, "trusted_schema", false)
}

pub(crate) fn restrict_reader(connection: &Connection) -> Result<()> {
    connection.pragma_update(None, "query_only", true)
}

pub(crate) fn verify_schema(connection: &Connection) -> Result<()> {
    connection.query_row("SELECT count(*) FROM sqlite_master", [], |row| {
        row.get::<_, i64>(0)
    })?;
    Ok(())
}
