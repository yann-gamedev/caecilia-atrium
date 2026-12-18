//! Runner migrasi skema (T-015).
//!
//! File `contracts/db/migrations/NNNN_*.sql` di-embed saat kompilasi dan
//! diterapkan berurutan. Setiap migrasi berjalan dalam satu transaksi
//! `IMMEDIATE` (writer lock) yang juga memeriksa ulang `schema_migrations`,
//! sehingga dua runner yang berjalan bersamaan tidak menerapkan migrasi yang
//! sama dua kali.

use rusqlite::{Connection, TransactionBehavior};
use sha2::{Digest, Sha256};
use thiserror::Error;

use crate::repo::migrations as repo;

/// Satu file migrasi yang di-embed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Migration {
    /// Nomor `NNNN` pada nama file.
    pub version: i64,
    /// Nama file tanpa ekstensi, misalnya `0001_init`.
    pub name: &'static str,
    /// Isi file persis seperti di repo (LF, lihat `.gitattributes`).
    pub sql: &'static str,
}

impl Migration {
    /// SHA-256 hex (huruf kecil) atas byte isi file.
    #[must_use]
    pub fn checksum(&self) -> String {
        checksum(self.sql)
    }
}

/// Semua migrasi, urut naik tanpa lompatan nomor.
///
/// Menambah migrasi = menambah file baru di `contracts/db/migrations/` dan
/// satu entri di sini. Test `embedded_list_matches_contract_directory`
/// gagal bila keduanya tidak sinkron.
pub const MIGRATIONS: &[Migration] = &[Migration {
    version: 1,
    name: "0001_init",
    sql: include_str!("../../../contracts/db/migrations/0001_init.sql"),
}];

/// Kegagalan menjalankan migrasi.
#[derive(Debug, Error)]
pub enum MigrationError {
    /// Checksum tersimpan berbeda atau versi tidak dikenal oleh build ini.
    #[error("MIGRATION_CHECKSUM_MISMATCH pada versi {version}")]
    ChecksumMismatch { version: i64 },
    #[error("Migrasi {name} gagal diterapkan")]
    Apply {
        name: &'static str,
        #[source]
        source: rusqlite::Error,
    },
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
}

/// Ringkasan satu kali menjalankan runner.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MigrationReport {
    /// Versi yang diterapkan oleh pemanggilan ini, urut naik.
    pub applied: Vec<i64>,
}

/// Validasi riwayat dan terapkan migrasi yang belum tercatat di `schema_migrations`.
///
/// Koneksi harus sudah dibuka lewat [`crate::connection::open_encrypted`].
/// Aman dipanggil berulang dan dari dua koneksi sekaligus.
///
/// # Errors
/// Mengembalikan error jika checksum berubah, versi tidak dikenal, atau SQLite
/// gagal. Migrasi yang gagal di-rollback utuh.
pub fn run(connection: &mut Connection) -> Result<MigrationReport, MigrationError> {
    run_with(connection, MIGRATIONS, utc_now)
}

/// Daftar migrasi yang sudah tercatat, urut versi.
///
/// # Errors
/// Mengembalikan error bila tabel tidak dapat dibaca.
pub fn applied_migrations(
    connection: &Connection,
) -> Result<Vec<AppliedMigration>, MigrationError> {
    Ok(repo::applied(connection)?
        .into_iter()
        .map(|row| AppliedMigration {
            version: row.version,
            name: row.name,
            checksum: row.checksum,
            applied_at: row.applied_at,
        })
        .collect())
}

/// Baris `schema_migrations`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppliedMigration {
    pub version: i64,
    pub name: String,
    pub checksum: String,
    pub applied_at: String,
}

fn run_with(
    connection: &mut Connection,
    migrations: &[Migration],
    now: fn() -> String,
) -> Result<MigrationReport, MigrationError> {
    let checksums: Vec<_> = migrations.iter().map(Migration::checksum).collect();
    let mut report = MigrationReport::default();
    loop {
        // Validasi dan terapkan satu migrasi di bawah writer lock yang sama.
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        if report.applied.is_empty() {
            repo::ensure_table(&transaction)?;
        }
        let applied = repo::applied(&transaction)?;
        for row in &applied {
            let index = migrations
                .binary_search_by_key(&row.version, |migration| migration.version)
                .map_err(|_| MigrationError::ChecksumMismatch {
                    version: row.version,
                })?;
            if row.checksum != checksums[index] {
                return Err(MigrationError::ChecksumMismatch {
                    version: row.version,
                });
            }
        }

        let pending = migrations.iter().zip(&checksums).find(|(migration, _)| {
            applied
                .binary_search_by_key(&migration.version, |row| row.version)
                .is_err()
        });
        let Some((migration, checksum)) = pending else {
            transaction.commit()?;
            return Ok(report);
        };
        let apply = |transaction: &rusqlite::Transaction<'_>| {
            repo::apply_script(transaction, migration.sql)?;
            repo::record(
                transaction,
                migration.version,
                migration.name,
                checksum,
                &now(),
            )
        };
        apply(&transaction).map_err(|source| MigrationError::Apply {
            name: migration.name,
            source,
        })?;
        transaction.commit()?;
        tracing::info!(
            version = migration.version,
            name = migration.name,
            "migrasi diterapkan"
        );
        report.applied.push(migration.version);
    }
}

fn checksum(sql: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let digest = Sha256::digest(sql.as_bytes());
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest.iter() {
        hex.push(char::from(HEX[usize::from(byte >> 4)]));
        hex.push(char::from(HEX[usize::from(byte & 0x0f)]));
    }
    hex
}

/// Waktu sekarang sebagai RFC 3339 UTC presisi detik, misalnya `2026-11-23T07:30:00Z`.
pub(crate) fn utc_now() -> String {
    format!("{:.0}", jiff::Timestamp::now())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;
    use crate::connection::open_encrypted;
    use crate::repo::migrations::test_support as inspect;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    const KEY: [u8; 32] = [0x5a; 32];
    const FIXED_NOW: fn() -> String = || "2026-11-23T07:30:00Z".to_owned();

    fn open(path: &Path) -> rusqlite::Result<Connection> {
        open_encrypted(path, &KEY)
    }

    #[test]
    fn empty_database_gets_33_tables_and_version_1() -> TestResult {
        let directory = tempfile::tempdir()?;
        let mut connection = open(&directory.path().join("atrium.db"))?;

        let report = run(&mut connection)?;

        assert_eq!(report.applied, vec![1]);
        assert_eq!(inspect::user_table_count(&connection)?, 33);
        let rows = applied_migrations(&connection)?;
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].version, 1);
        assert_eq!(rows[0].name, "0001_init");
        assert_eq!(rows[0].checksum, MIGRATIONS[0].checksum());
        Ok(())
    }

    #[test]
    fn running_twice_is_idempotent() -> TestResult {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("atrium.db");
        let mut connection = open(&path)?;
        run(&mut connection)?;
        let first = applied_migrations(&connection)?;

        assert_eq!(run(&mut connection)?.applied, Vec::<i64>::new());
        drop(connection);
        let mut reopened = open(&path)?;
        assert_eq!(run(&mut reopened)?.applied, Vec::<i64>::new());

        assert_eq!(applied_migrations(&reopened)?, first);
        assert_eq!(inspect::user_table_count(&reopened)?, 33);
        Ok(())
    }

    #[test]
    fn foreign_key_check_is_empty() -> TestResult {
        let directory = tempfile::tempdir()?;
        let mut connection = open(&directory.path().join("atrium.db"))?;
        run(&mut connection)?;
        assert_eq!(inspect::foreign_key_violations(&connection)?, 0);
        Ok(())
    }

    #[test]
    fn modified_checksum_blocks_rerun_and_pending_migrations() -> TestResult {
        let directory = tempfile::tempdir()?;
        let mut connection = open(&directory.path().join("atrium.db"))?;
        run(&mut connection)?;
        inspect::set_checksum(&connection, 1, "modified")?;

        assert!(matches!(
            run(&mut connection),
            Err(MigrationError::ChecksumMismatch { version: 1 })
        ));
        let pending = [
            MIGRATIONS[0],
            Migration {
                version: 2,
                name: "0002_probe",
                sql: inspect::CREATE_PROBE_TABLE,
            },
        ];
        assert!(matches!(
            run_with(&mut connection, &pending, FIXED_NOW),
            Err(MigrationError::ChecksumMismatch { version: 1 })
        ));
        assert_eq!(inspect::user_table_count(&connection)?, 33);
        let applied = applied_migrations(&connection)?;
        assert_eq!(applied.len(), 1);
        assert_eq!(applied[0].checksum, "modified");
        Ok(())
    }

    #[test]
    fn unrecognized_applied_version_is_rejected() -> TestResult {
        let directory = tempfile::tempdir()?;
        let mut connection = open(&directory.path().join("atrium.db"))?;
        run(&mut connection)?;
        let transaction = connection.transaction()?;
        repo::record(&transaction, 2, "0002_unknown", "unknown", &FIXED_NOW())?;
        transaction.commit()?;

        assert!(matches!(
            run(&mut connection),
            Err(MigrationError::ChecksumMismatch { version: 2 })
        ));
        Ok(())
    }

    #[test]
    fn concurrent_runners_apply_each_migration_once() -> TestResult {
        let directory = tempfile::tempdir()?;
        let path = directory.path().join("atrium.db");
        // Buat file + WAL dulu agar kedua thread hanya berebut writer lock.
        drop(open(&path)?);

        let results = std::thread::scope(|scope| {
            let handles: Vec<_> = (0..2)
                .map(|_| {
                    scope.spawn(|| -> Result<Vec<i64>, String> {
                        let mut connection = open(&path).map_err(|error| error.to_string())?;
                        run(&mut connection)
                            .map(|report| report.applied)
                            .map_err(|error| format!("{error:?}"))
                    })
                })
                .collect();
            handles
                .into_iter()
                .map(|handle| handle.join().map_err(|_| "runner panic".to_owned())?)
                .collect::<Result<Vec<_>, String>>()
        })?;

        let mut applied: Vec<i64> = results.into_iter().flatten().collect();
        applied.sort_unstable();
        assert_eq!(applied, vec![1]);
        let connection = open(&path)?;
        assert_eq!(applied_migrations(&connection)?.len(), 1);
        Ok(())
    }

    #[test]
    fn failed_migration_rolls_back_and_keeps_earlier_ones() -> TestResult {
        const BROKEN: &[Migration] = &[
            Migration {
                version: 1,
                name: "0001_ok",
                sql: inspect::CREATE_PROBE_TABLE,
            },
            Migration {
                version: 2,
                name: "0002_broken",
                sql: inspect::BROKEN_MIGRATION,
            },
        ];
        let directory = tempfile::tempdir()?;
        let mut connection = open(&directory.path().join("atrium.db"))?;

        let error = run_with(&mut connection, BROKEN, FIXED_NOW);

        assert!(matches!(
            error,
            Err(MigrationError::Apply {
                name: "0002_broken",
                ..
            })
        ));
        let rows = applied_migrations(&connection)?;
        assert_eq!(
            rows.iter().map(|row| row.version).collect::<Vec<_>>(),
            vec![1]
        );
        assert_eq!(rows[0].applied_at, "2026-11-23T07:30:00Z");
        // schema_migrations + a; tabel b ikut di-rollback.
        assert_eq!(inspect::user_table_count(&connection)?, 2);
        Ok(())
    }

    #[test]
    fn bootstrap_table_matches_0001_definition() -> TestResult {
        let directory = tempfile::tempdir()?;
        let bootstrap = open(&directory.path().join("bootstrap.db"))?;
        let mut bootstrap = bootstrap;
        run_with(&mut bootstrap, &[], FIXED_NOW)?;
        let contract = open(&directory.path().join("contract.db"))?;
        inspect::execute_script(&contract, MIGRATIONS[0].sql)?;

        assert_eq!(
            inspect::columns(&bootstrap, "schema_migrations")?,
            inspect::columns(&contract, "schema_migrations")?
        );
        assert!(inspect::is_strict(&bootstrap, "schema_migrations")?);
        assert!(inspect::is_strict(&contract, "schema_migrations")?);
        Ok(())
    }

    #[test]
    fn embedded_list_matches_contract_directory() -> TestResult {
        let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../contracts/db/migrations");
        let mut files: Vec<String> = std::fs::read_dir(&directory)?
            .map(|entry| entry.map(|entry| entry.file_name().to_string_lossy().into_owned()))
            .collect::<Result<_, _>>()?;
        files.retain(|name| name.ends_with(".sql"));
        files.sort();

        let embedded: Vec<String> = MIGRATIONS
            .iter()
            .map(|m| format!("{}.sql", m.name))
            .collect();
        assert_eq!(files, embedded);
        for (index, migration) in MIGRATIONS.iter().enumerate() {
            let expected = i64::try_from(index)? + 1;
            assert_eq!(
                migration.version, expected,
                "nomor harus naik tanpa lompatan"
            );
            assert!(migration.name.starts_with(&format!("{expected:04}_")));
            let on_disk = std::fs::read(directory.join(format!("{}.sql", migration.name)))?;
            assert_eq!(
                on_disk,
                migration.sql.as_bytes(),
                "{} berbeda dari file",
                migration.name
            );
        }
        Ok(())
    }

    #[test]
    fn migrations_use_lf_so_checksums_match_across_machines() {
        for migration in MIGRATIONS {
            assert!(
                !migration.sql.contains('\r'),
                "{} berisi CR; checkout ulang dengan .gitattributes eol=lf",
                migration.name
            );
        }
    }

    #[test]
    fn checksum_is_lowercase_sha256_hex() {
        assert_eq!(
            checksum("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(MIGRATIONS[0].checksum().len(), 64);
    }

    #[test]
    fn applied_at_is_rfc3339_utc_seconds() -> TestResult {
        let now = utc_now();
        assert_eq!(now.len(), "2026-11-23T07:30:00Z".len(), "{now}");
        assert!(now.ends_with('Z'));
        let parsed: jiff::Timestamp = now.parse()?;
        assert_eq!(parsed.subsec_nanosecond(), 0);
        Ok(())
    }
}
