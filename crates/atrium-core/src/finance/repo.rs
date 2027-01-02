//! Kontrak penyimpanan keuangan. Implementasinya ada di `atrium-db`.

use std::future::Future;

use super::CurrencyDTO;
use crate::error::AppError;

/// Penyimpanan data keuangan.
pub trait FinanceRepo: Send + Sync {
    /// Semua mata uang, termasuk yang nonaktif, urut kode.
    ///
    /// # Errors
    /// Mengembalikan [`AppError`] jika database gagal dibaca atau baris
    /// tersimpan tidak valid.
    fn list_currencies(&self) -> impl Future<Output = Result<Vec<CurrencyDTO>, AppError>> + Send;
}
