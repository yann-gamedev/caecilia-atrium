//! Lapisan database Caecilia Atrium (ADR-014).
//!
//! SQL hanya boleh ada di `src/repo/`.

pub mod connection;
pub mod migrate;
pub mod paths;
pub mod reader;
mod repo;
pub mod writer;

use std::path::{Path, PathBuf};

use atrium_core::error::{AppError, ErrorCode};
use atrium_secrets::SecretStore;

pub use reader::Db;

use crate::{
    connection::{KeyError, load_or_create_key, open_encrypted},
    migrate::MigrationError,
    reader::ReadError,
    writer::{WriteError, Writer},
};

/// Database aplikasi yang sudah dibuka, dimigrasi, dan siap dipakai.
pub struct OpenedDb {
    pub db: Db,
    /// Versi tertinggi di `schema_migrations`, juga saat database dibuka ulang.
    pub schema_version: i64,
    /// Direktori data aplikasi, hanya untuk ditampilkan.
    pub data_dir: PathBuf,
}

impl Db {
    /// Buka database aplikasi di `%APPDATA%\CaeciliaAtrium` dengan kunci dari
    /// Windows Credential Manager, jalankan migrasi, lalu siapkan writer dan dua reader.
    ///
    /// # Errors
    /// Mengembalikan [`AppError`] tanpa teks SQL, path, atau detail kredensial.
    #[cfg(windows)]
    pub fn open_app() -> Result<OpenedDb, AppError> {
        let path = paths::db_path().map_err(|_| AppError::new(ErrorCode::DbUnavailable))?;
        Self::open_at(&path, &atrium_secrets::KeyringStore)
    }

    /// Penyimpanan kredensial produksi hanya tersedia di Windows.
    ///
    /// # Errors
    /// Selalu mengembalikan `SECRET_STORE_UNAVAILABLE`.
    #[cfg(not(windows))]
    pub fn open_app() -> Result<OpenedDb, AppError> {
        Err(AppError::new(ErrorCode::SecretStoreUnavailable))
    }

    /// Buka `db_path` dengan kunci dari `store`. Dipakai `open_app` dan test.
    pub(crate) fn open_at(db_path: &Path, store: &dyn SecretStore) -> Result<OpenedDb, AppError> {
        let data_dir = db_path
            .parent()
            .ok_or_else(|| AppError::new(ErrorCode::DbUnavailable))?
            .to_path_buf();
        let key = load_or_create_key(store)?;
        let key: &[u8; 32] = key
            .as_bytes()
            .try_into()
            .map_err(|_| AppError::new(ErrorCode::SecretStoreUnavailable))?;

        let open = || open_encrypted(db_path, key).map_err(|error| sqlite_app_error(&error));
        let mut writer = open()?;
        migrate::run(&mut writer)?;
        let schema_version = migrate::applied_migrations(&writer)?
            .last()
            .map_or(0, |migration| migration.version);
        let readers = [open()?, open()?];
        let writer = Writer::start(writer).map_err(|_| AppError::internal())?;
        let db = Db::new(writer, readers).map_err(|error| sqlite_app_error(&error))?;
        Ok(OpenedDb {
            db,
            schema_version,
            data_dir,
        })
    }
}

/// Petakan galat rusqlite ke [`AppError`] tanpa membawa teks SQL, nama tabel,
/// atau pesan SQLite.
///
/// `SQLITE_BUSY` dan `SQLITE_LOCKED` menjadi `DB_LOCKED` (retryable).
/// Galat lain menjadi `INTERNAL`. Hanya kode numerik SQLite yang dicatat ke log.
#[must_use]
pub fn sqlite_app_error(error: &rusqlite::Error) -> AppError {
    tracing::warn!(
        sqlite_extended_code = error.sqlite_error().map(|code| code.extended_code),
        "Operasi SQLite gagal"
    );
    match error.sqlite_error_code() {
        Some(rusqlite::ErrorCode::DatabaseBusy | rusqlite::ErrorCode::DatabaseLocked) => {
            AppError::new(ErrorCode::DbLocked)
        }
        _ => AppError::internal(),
    }
}

impl From<KeyError> for AppError {
    fn from(error: KeyError) -> Self {
        match error {
            KeyError::Store(_) | KeyError::InvalidLength | KeyError::InitializationUnavailable => {
                Self::new(ErrorCode::SecretStoreUnavailable)
            }
            KeyError::RandomnessUnavailable => Self::internal(),
        }
    }
}

impl From<MigrationError> for AppError {
    fn from(error: MigrationError) -> Self {
        match error {
            MigrationError::ChecksumMismatch { version } => {
                tracing::error!(version, "checksum migrasi tidak cocok");
                Self::new(ErrorCode::MigrationChecksumMismatch)
            }
            MigrationError::Apply { source, .. } | MigrationError::Sqlite(source) => {
                sqlite_app_error(&source)
            }
        }
    }
}

impl From<ReadError> for AppError {
    fn from(error: ReadError) -> Self {
        match error {
            ReadError::Database(source) => sqlite_app_error(&source),
            ReadError::Unavailable | ReadError::Task(_) => Self::internal(),
        }
    }
}

impl From<WriteError> for AppError {
    fn from(error: WriteError) -> Self {
        match error {
            WriteError::Database(source) => sqlite_app_error(&source),
            WriteError::Unavailable => Self::internal(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo::{migrations::test_support as inspect, writer_test as queries};
    use atrium_secrets::{MemoryStore, SecretBytes, SecretStoreError};
    use rusqlite::ffi;
    use tokio::runtime::Builder;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    struct FailingStore;

    impl SecretStore for FailingStore {
        fn get(&self, _: &str) -> atrium_secrets::Result<Option<SecretBytes>> {
            Err(SecretStoreError::Unavailable)
        }

        fn set(&self, _: &str, _: &SecretBytes) -> atrium_secrets::Result<()> {
            Err(SecretStoreError::Unavailable)
        }

        fn delete(&self, _: &str) -> atrium_secrets::Result<()> {
            Err(SecretStoreError::Unavailable)
        }
    }

    fn sqlite_failure(code: i32, message: &str) -> rusqlite::Error {
        rusqlite::Error::SqliteFailure(ffi::Error::new(code), Some(message.to_owned()))
    }

    /// Semua representasi yang bisa sampai ke log aplikasi atau WebView.
    fn rendered(error: &AppError) -> String {
        format!("{error} {error:?} {:?}", error.to_dto("req-1"))
    }

    fn assert_redacted(error: &AppError, forbidden: &[&str]) {
        let text = rendered(error).to_lowercase();
        for word in forbidden {
            assert!(
                !text.contains(&word.to_lowercase()),
                "{word:?} bocor ke {text:?}"
            );
        }
    }

    fn key_of(store: &MemoryStore) -> Result<[u8; 32], Box<dyn std::error::Error>> {
        let key = store.get("db-key")?.ok_or("db-key belum tersimpan")?;
        Ok(key.as_bytes().try_into()?)
    }

    #[test]
    fn busy_and_locked_map_to_retryable_db_locked() {
        for code in [
            ffi::SQLITE_BUSY,
            ffi::SQLITE_LOCKED,
            ffi::SQLITE_BUSY_SNAPSHOT,
        ] {
            let error = sqlite_app_error(&sqlite_failure(
                code,
                "database is locked: INSERT (accounts)",
            ));
            assert_eq!(error.code(), ErrorCode::DbLocked);
            assert!(error.to_dto("req-1").retryable);
            assert_redacted(&error, &["INSERT", "accounts"]);
        }
    }

    #[test]
    fn other_sqlite_errors_map_to_internal_without_sql_text() {
        let errors = [
            sqlite_failure(
                ffi::SQLITE_ERROR,
                "near \"SELECT\": syntax error (accounts)",
            ),
            sqlite_failure(
                ffi::SQLITE_CONSTRAINT,
                "UNIQUE constraint failed: accounts.name (INSERT)",
            ),
            rusqlite::Error::InvalidColumnName("accounts".to_owned()),
            rusqlite::Error::QueryReturnedNoRows,
        ];
        for error in &errors {
            let mapped = sqlite_app_error(error);
            assert_eq!(mapped.code(), ErrorCode::Internal);
            assert!(!mapped.to_dto("req-1").retryable);
            assert_redacted(&mapped, &["SELECT", "INSERT", "accounts", "constraint"]);
        }
    }

    #[test]
    fn real_sqlite_errors_are_redacted() -> TestResult {
        let directory = tempfile::tempdir()?;
        let connection = open_encrypted(directory.path().join("redact.db"), &[3; 32])?;

        // Tabel `writes` belum ada: pesan asli SQLite menyebut nama tabel.
        let missing = queries::count(&connection)
            .err()
            .ok_or("count harus gagal")?;
        assert!(missing.to_string().contains("writes"));
        let mapped = sqlite_app_error(&missing);
        assert_eq!(mapped.code(), ErrorCode::Internal);
        assert_redacted(&mapped, &["SELECT", "INSERT", "writes", "no such table"]);

        let missing = queries::insert(&connection, 1)
            .err()
            .ok_or("insert harus gagal")?;
        assert!(missing.to_string().contains("writes"));
        assert_redacted(
            &AppError::from(WriteError::Database(missing)),
            &["SELECT", "INSERT", "writes"],
        );
        Ok(())
    }

    #[test]
    fn read_write_and_migration_errors_keep_specific_codes() {
        let busy = || sqlite_failure(ffi::SQLITE_BUSY, "database is locked");
        assert_eq!(
            AppError::from(ReadError::Database(busy())).code(),
            ErrorCode::DbLocked
        );
        assert_eq!(
            AppError::from(WriteError::Database(busy())).code(),
            ErrorCode::DbLocked
        );
        assert_eq!(
            AppError::from(MigrationError::Sqlite(busy())).code(),
            ErrorCode::DbLocked
        );
        assert_eq!(
            AppError::from(MigrationError::Apply {
                name: "0001_init",
                source: sqlite_failure(ffi::SQLITE_ERROR, "no such table: accounts"),
            })
            .code(),
            ErrorCode::Internal
        );
        assert_eq!(
            AppError::from(MigrationError::ChecksumMismatch { version: 1 }).code(),
            ErrorCode::MigrationChecksumMismatch
        );
        assert_eq!(
            AppError::from(ReadError::Unavailable).code(),
            ErrorCode::Internal
        );
        assert_eq!(
            AppError::from(WriteError::Unavailable).code(),
            ErrorCode::Internal
        );
        assert_eq!(
            AppError::from(KeyError::Store(SecretStoreError::Unavailable)).code(),
            ErrorCode::SecretStoreUnavailable
        );
        assert_eq!(
            AppError::from(KeyError::InvalidLength).code(),
            ErrorCode::SecretStoreUnavailable
        );
    }

    #[test]
    fn opens_migrates_and_reports_version_on_first_and_later_opens() -> TestResult {
        let directory = tempfile::tempdir()?;
        let data_dir = directory.path().join("CaeciliaAtrium");
        std::fs::create_dir_all(&data_dir)?;
        let path = data_dir.join("atrium.db");
        let store = MemoryStore::default();
        let latest = migrate::MIGRATIONS
            .last()
            .map(|migration| migration.version)
            .ok_or("tidak ada migrasi")?;

        let first = Db::open_at(&path, &store)?;
        assert_eq!(first.schema_version, latest);
        assert_eq!(first.data_dir, data_dir);
        let key = key_of(&store)?;

        let runtime = Builder::new_current_thread().build()?;
        let tables = runtime.block_on(first.db.read(inspect::user_table_count))?;
        assert_eq!(tables, 33);
        // Reader bersifat query-only, writer tetap dapat menulis.
        assert!(
            runtime
                .block_on(first.db.read(queries::create_table))
                .is_err()
        );
        runtime.block_on(first.db.writer().write(|tx| queries::create_table(tx)))?;
        drop(first);

        let second = Db::open_at(&path, &store)?;
        assert_eq!(second.schema_version, latest);
        assert!(key_of(&store)? == key, "kunci tidak boleh diganti");
        assert_eq!(runtime.block_on(second.db.read(queries::count))?, 0);
        Ok(())
    }

    #[test]
    fn modified_migration_checksum_is_reported_on_open() -> TestResult {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("atrium.db");
        let store = MemoryStore::default();
        drop(Db::open_at(&path, &store)?);

        let connection = open_encrypted(&path, &key_of(&store)?)?;
        inspect::set_checksum(&connection, 1, "modified")?;
        drop(connection);

        let error = Db::open_at(&path, &store).err().ok_or("open harus gagal")?;
        assert_eq!(error.code(), ErrorCode::MigrationChecksumMismatch);
        Ok(())
    }

    #[test]
    fn secret_store_failures_use_specific_code() -> TestResult {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("atrium.db");

        let error = Db::open_at(&path, &FailingStore)
            .err()
            .ok_or("open harus gagal")?;
        assert_eq!(error.code(), ErrorCode::SecretStoreUnavailable);

        let store = MemoryStore::default();
        store.set("db-key", &SecretBytes::new(vec![1, 2, 3]))?;
        let error = Db::open_at(&path, &store).err().ok_or("open harus gagal")?;
        assert_eq!(error.code(), ErrorCode::SecretStoreUnavailable);
        assert!(!path.exists(), "database tidak boleh dibuat tanpa kunci");
        Ok(())
    }

    #[test]
    fn wrong_key_fails_without_exposing_details() -> TestResult {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("atrium.db");
        drop(Db::open_at(&path, &MemoryStore::default())?);

        let error = Db::open_at(&path, &MemoryStore::default())
            .err()
            .ok_or("kunci lain harus ditolak")?;
        assert_eq!(error.code(), ErrorCode::Internal);
        assert_redacted(&error, &["sqlite_master", "SELECT", "atrium.db"]);
        Ok(())
    }
}
