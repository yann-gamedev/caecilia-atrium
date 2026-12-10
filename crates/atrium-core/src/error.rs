//! Galat domain dan representasinya dalam kontrak IPC.

use serde::Serialize;
use thiserror::Error;

/// Kode galat stabil yang dapat dipakai klien untuk menentukan respons.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ErrorCode {
    ValidationFailed,
    NotFound,
    Conflict,
    CategoryTypeMismatch,
    CurrencyInactive,
    InUse,
    DbLocked,
    DbUnavailable,
    MigrationChecksumMismatch,
    SecretStoreUnavailable,
    BackupFailed,
    RestoreIntegrityFailed,
    ExportFailed,
    SettingNotAllowed,
    ModuleDisabled,
    Internal,
}

/// Galat aplikasi dengan pesan yang dapat langsung ditampilkan.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("{message}")]
pub struct AppError {
    code: ErrorCode,
    message: &'static str,
    field: Option<String>,
    retryable: bool,
}

impl AppError {
    /// Buat galat dengan pesan baku dalam Bahasa Indonesia.
    pub fn new(code: ErrorCode) -> Self {
        let message = match code {
            ErrorCode::ValidationFailed => "Periksa kembali data yang dimasukkan.",
            ErrorCode::NotFound => "Data tidak ditemukan.",
            ErrorCode::Conflict => "Perubahan berbenturan dengan data yang sudah ada.",
            ErrorCode::CategoryTypeMismatch => {
                "Jenis kategori tidak sesuai dengan jenis transaksi."
            }
            ErrorCode::CurrencyInactive => "Mata uang ini tidak aktif.",
            ErrorCode::InUse => "Data masih digunakan.",
            ErrorCode::DbLocked => "Basis data sedang terkunci. Coba lagi.",
            ErrorCode::DbUnavailable => "Basis data tidak dapat diakses.",
            ErrorCode::MigrationChecksumMismatch => "Pemeriksaan riwayat migrasi basis data gagal.",
            ErrorCode::SecretStoreUnavailable => "Penyimpanan kredensial tidak dapat diakses.",
            ErrorCode::BackupFailed => "Cadangan tidak berhasil dibuat.",
            ErrorCode::RestoreIntegrityFailed => "Pemeriksaan integritas cadangan gagal.",
            ErrorCode::ExportFailed => "Data tidak berhasil diekspor.",
            ErrorCode::SettingNotAllowed => "Pengaturan ini tidak dapat diubah.",
            ErrorCode::ModuleDisabled => "Modul ini sedang nonaktif.",
            ErrorCode::Internal => "Terjadi kesalahan pada aplikasi.",
        };
        Self {
            code,
            message,
            field: None,
            retryable: code == ErrorCode::DbLocked,
        }
    }

    /// Gunakan nama field dari kontrak dan pesan Bahasa Indonesia yang ditulis di kode.
    pub fn validation(field: &'static str, message: &'static str) -> Self {
        Self {
            code: ErrorCode::ValidationFailed,
            message,
            field: Some(field.to_owned()),
            retryable: false,
        }
    }

    /// Gunakan pesan Bahasa Indonesia yang ditulis di kode untuk data yang tidak ditemukan.
    pub fn not_found(message: &'static str) -> Self {
        Self {
            message,
            ..Self::new(ErrorCode::NotFound)
        }
    }

    /// Petakan kegagalan internal ke pesan umum yang dapat ditampilkan.
    pub fn internal() -> Self {
        Self::new(ErrorCode::Internal)
    }

    /// Akses kode untuk penanganan galat di Rust.
    pub fn code(&self) -> ErrorCode {
        self.code
    }

    /// Konversi ke respons IPC dengan ID yang dibuat oleh pemanggil untuk permintaan ini.
    pub fn to_dto(&self, request_id: impl Into<String>) -> AppErrorDTO {
        AppErrorDTO {
            code: self.code,
            message: self.message,
            request_id: request_id.into(),
            retryable: self.retryable,
            field: self.field.clone(),
        }
    }
}

/// Payload galat yang dikirim ke klien IPC.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppErrorDTO {
    pub code: ErrorCode,
    pub message: &'static str,
    pub request_id: String,
    pub retryable: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, to_value};

    #[test]
    fn serializes_error_code_in_upper_snake_case() {
        assert_eq!(
            to_value(ErrorCode::CategoryTypeMismatch).unwrap(),
            json!("CATEGORY_TYPE_MISMATCH"),
        );
    }

    #[test]
    fn serializes_validation_dto_with_contract_keys() {
        let error = AppError::validation("amountMinor", "Jumlah harus lebih besar dari nol.");
        assert_eq!(
            to_value(error.to_dto("req-123")).unwrap(),
            json!({
                "code": "VALIDATION_FAILED",
                "message": "Jumlah harus lebih besar dari nol.",
                "requestId": "req-123",
                "retryable": false,
                "field": "amountMinor",
            })
        );
    }

    #[test]
    fn serializes_retryable_error_without_field() {
        let error = AppError::new(ErrorCode::DbLocked);
        assert_eq!(
            to_value(error.to_dto("req-456")).unwrap(),
            json!({
                "code": "DB_LOCKED",
                "message": "Basis data sedang terkunci. Coba lagi.",
                "requestId": "req-456",
                "retryable": true,
            })
        );
    }
}
