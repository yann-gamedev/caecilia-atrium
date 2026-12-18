//! Kontrak penyimpanan pengaturan. Implementasinya ada di `atrium-db`.

use std::{collections::HashMap, future::Future};

use serde_json::Value;

use crate::error::AppError;

/// Penyimpanan key-value pengaturan aplikasi.
///
/// Repo tidak memvalidasi key atau nilai; aturan itu milik service settings.
pub trait SettingsRepo: Send + Sync {
    /// Semua pengaturan yang tersimpan, dengan key sebagai `setting_key`.
    ///
    /// # Errors
    /// Mengembalikan [`AppError`] jika database gagal dibaca atau nilai
    /// tersimpan bukan JSON yang valid.
    fn get_all(&self) -> impl Future<Output = Result<HashMap<String, Value>, AppError>> + Send;

    /// Simpan `value` untuk `key`, menimpa nilai lama jika sudah ada.
    ///
    /// # Errors
    /// Mengembalikan [`AppError`] jika database gagal ditulis.
    fn upsert(
        &self,
        key: String,
        value: Value,
    ) -> impl Future<Output = Result<(), AppError>> + Send;
}
