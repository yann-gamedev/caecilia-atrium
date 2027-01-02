//! SQL tabel keuangan dan implementasi [`FinanceRepo`] untuk [`Db`].

use atrium_core::{
    error::AppError,
    finance::{CurrencyDTO, FinanceRepo},
    money::CurrencyCode,
};
use rusqlite::{Connection, Result, types::Type};

use crate::Db;

fn select_currencies(connection: &Connection) -> Result<Vec<CurrencyDTO>> {
    let mut statement = connection.prepare(
        "SELECT currency_code, minor_unit_exponent, display_name, is_active
         FROM currencies ORDER BY currency_code",
    )?;
    let rows = statement.query_map([], |row| {
        let code: String = row.get(0)?;
        Ok(CurrencyDTO {
            currency_code: CurrencyCode::parse(&code).map_err(|error| {
                rusqlite::Error::FromSqlConversionFailure(0, Type::Text, Box::new(error))
            })?,
            minor_unit_exponent: row.get(1)?,
            display_name: row.get(2)?,
            is_active: row.get(3)?,
        })
    })?;
    rows.collect()
}

impl FinanceRepo for Db {
    async fn list_currencies(&self) -> Result<Vec<CurrencyDTO>, AppError> {
        Ok(self.read(select_currencies).await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use atrium_core::error::ErrorCode;
    use atrium_secrets::MemoryStore;
    use tokio::runtime::{Builder, Runtime};

    type TestResult = std::result::Result<(), Box<dyn std::error::Error>>;

    fn open() -> std::result::Result<(tempfile::TempDir, Db, Runtime), Box<dyn std::error::Error>> {
        let directory = tempfile::tempdir()?;
        let opened = Db::open_at(&directory.path().join("atrium.db"), &MemoryStore::default())?;
        let runtime = Builder::new_current_thread().build()?;
        Ok((directory, opened.db, runtime))
    }

    #[test]
    fn new_database_lists_the_seeded_currencies() -> TestResult {
        let (_directory, db, runtime) = open()?;
        let currencies = runtime.block_on(db.list_currencies())?;
        let found: Vec<_> = currencies
            .iter()
            .map(|c| (c.currency_code.as_str(), c.minor_unit_exponent, c.is_active))
            .collect();
        assert_eq!(
            found,
            [("EUR", 2, true), ("IDR", 0, true), ("USD", 2, true)]
        );
        assert!(currencies.iter().all(|c| !c.display_name.is_empty()));
        Ok(())
    }

    #[test]
    fn inactive_currencies_are_listed_and_marked() -> TestResult {
        let (_directory, db, runtime) = open()?;
        runtime.block_on(db.writer().write(|tx| {
            tx.execute(
                "UPDATE currencies SET is_active = 0 WHERE currency_code = 'EUR'",
                [],
            )
        }))?;
        let inactive: Vec<_> = runtime
            .block_on(db.list_currencies())?
            .into_iter()
            .filter(|c| !c.is_active)
            .map(|c| c.currency_code.to_string())
            .collect();
        assert_eq!(inactive, ["EUR"]);
        Ok(())
    }

    #[test]
    fn invalid_stored_code_is_reported_as_internal() -> TestResult {
        let (_directory, db, runtime) = open()?;
        // Skema hanya memeriksa panjang kode, bukan hurufnya.
        runtime.block_on(db.writer().write(|tx| {
            tx.execute(
                "INSERT INTO currencies (currency_code, minor_unit_exponent, display_name)
                 VALUES ('us1', 2, 'Rusak')",
                [],
            )
        }))?;
        let error = runtime
            .block_on(db.list_currencies())
            .err()
            .ok_or("kode rusak harus ditolak")?;
        assert_eq!(error.code(), ErrorCode::Internal);
        Ok(())
    }
}
