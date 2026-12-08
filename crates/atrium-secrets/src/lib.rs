//! Penyimpanan secret biner Caecilia Atrium (ADR-004, ADR-014).
//!
//! Gunakan nama tetap seperti `db-key` sebagai identitas penyimpanan.

use std::{
    collections::HashMap,
    fmt,
    sync::{Mutex, MutexGuard},
};

use thiserror::Error;
use zeroize::Zeroizing;

/// Secret biner yang memorinya dibersihkan ketika nilai ini dilepas.
pub struct SecretBytes(Zeroizing<Vec<u8>>);

impl SecretBytes {
    #[must_use]
    pub fn new(bytes: Vec<u8>) -> Self {
        Self(Zeroizing::new(bytes))
    }

    /// Meminjam byte secret untuk operasi yang membutuhkannya.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        self.0.as_slice()
    }
}

impl fmt::Debug for SecretBytes {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SecretBytes(***)")
    }
}

/// Error penyimpanan tanpa data credential atau detail mentah dari backend.
#[derive(Debug, Error)]
pub enum SecretStoreError {
    #[error("Nama secret tidak valid")]
    InvalidName,
    #[error("Penyimpanan secret tidak tersedia atau operasi gagal")]
    Unavailable,
}

pub type Result<T> = std::result::Result<T, SecretStoreError>;

/// Penyimpanan secret bernama.
pub trait SecretStore: Send + Sync {
    /// Membaca secret, atau `None` jika belum tersimpan.
    fn get(&self, name: &str) -> Result<Option<SecretBytes>>;

    /// Membuat atau menimpa secret untuk nama yang sama.
    fn set(&self, name: &str, secret: &SecretBytes) -> Result<()>;

    /// Menghapus secret. Nama yang belum tersimpan dianggap sudah terhapus.
    fn delete(&self, name: &str) -> Result<()>;
}

fn validate_name(name: &str) -> Result<()> {
    if name.is_empty() || name.contains('\0') {
        return Err(SecretStoreError::InvalidName);
    }
    Ok(())
}

/// Penyimpanan produksi menggunakan Windows Credential Manager.
#[cfg(windows)]
#[derive(Default)]
pub struct KeyringStore;

#[cfg(windows)]
impl KeyringStore {
    fn entry(name: &str) -> Result<keyring::v1::Entry> {
        validate_name(name)?;
        keyring::v1::Entry::new("CaeciliaAtrium", name).map_err(|_| SecretStoreError::Unavailable)
    }
}

#[cfg(windows)]
impl SecretStore for KeyringStore {
    fn get(&self, name: &str) -> Result<Option<SecretBytes>> {
        match Self::entry(name)?.get_secret() {
            Ok(bytes) => Ok(Some(SecretBytes::new(bytes))),
            Err(keyring::v1::Error::NoEntry) => Ok(None),
            Err(_) => Err(SecretStoreError::Unavailable),
        }
    }

    fn set(&self, name: &str, secret: &SecretBytes) -> Result<()> {
        Self::entry(name)?
            .set_secret(secret.as_bytes())
            .map_err(|_| SecretStoreError::Unavailable)
    }

    fn delete(&self, name: &str) -> Result<()> {
        match Self::entry(name)?.delete_credential() {
            Ok(()) | Err(keyring::v1::Error::NoEntry) => Ok(()),
            Err(_) => Err(SecretStoreError::Unavailable),
        }
    }
}

/// Penyimpanan dalam memori untuk test lintas crate.
#[derive(Default)]
pub struct MemoryStore {
    entries: Mutex<HashMap<String, SecretBytes>>,
}

impl MemoryStore {
    fn entries(&self, name: &str) -> Result<MutexGuard<'_, HashMap<String, SecretBytes>>> {
        validate_name(name)?;
        self.entries
            .lock()
            .map_err(|_| SecretStoreError::Unavailable)
    }
}

impl SecretStore for MemoryStore {
    fn get(&self, name: &str) -> Result<Option<SecretBytes>> {
        Ok(self
            .entries(name)?
            .get(name)
            .map(|secret| SecretBytes::new(secret.as_bytes().to_vec())))
    }

    fn set(&self, name: &str, secret: &SecretBytes) -> Result<()> {
        self.entries(name)?.insert(
            name.to_owned(),
            SecretBytes::new(secret.as_bytes().to_vec()),
        );
        Ok(())
    }

    fn delete(&self, name: &str) -> Result<()> {
        self.entries(name)?.remove(name);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exercise_store(store: &dyn SecretStore, name: &str) -> Result<()> {
        assert!(store.get(name)?.is_none());
        let first = SecretBytes::new(vec![0, 1, 255]);
        store.set(name, &first)?;
        assert_eq!(
            store.get(name)?.as_ref().map(SecretBytes::as_bytes),
            Some(first.as_bytes())
        );

        let replacement = SecretBytes::new(vec![128, 0]);
        store.set(name, &replacement)?;
        assert_eq!(
            store.get(name)?.as_ref().map(SecretBytes::as_bytes),
            Some(replacement.as_bytes())
        );

        store.delete(name)?;
        assert!(store.get(name)?.is_none());
        store.delete(name)
    }

    #[test]
    fn memory_store_round_trips_binary_secrets() -> Result<()> {
        exercise_store(&MemoryStore::default(), "test-secret")
    }

    #[test]
    fn secret_debug_masks_its_contents() {
        let secret = SecretBytes::new(b"example-secret".to_vec());
        assert_eq!(format!("{secret:?}"), "SecretBytes(***)");
    }

    #[test]
    fn memory_store_rejects_empty_and_nul_names() {
        let store = MemoryStore::default();
        let secret = SecretBytes::new(vec![1]);
        for name in ["", "test\0name"] {
            assert!(matches!(
                store.get(name),
                Err(SecretStoreError::InvalidName)
            ));
            assert!(matches!(
                store.set(name, &secret),
                Err(SecretStoreError::InvalidName)
            ));
            assert!(matches!(
                store.delete(name),
                Err(SecretStoreError::InvalidName)
            ));
        }
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "requires an interactive Windows account with Credential Manager"]
    fn windows_credential_manager_round_trip() -> Result<()> {
        use std::time::{SystemTime, UNIX_EPOCH};

        struct Cleanup<'a>(&'a str);
        impl Drop for Cleanup<'_> {
            fn drop(&mut self) {
                let _ = KeyringStore.delete(self.0);
            }
        }

        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("valid clock")
            .as_nanos();
        let name = format!("t012-smoke-{}-{nonce}", std::process::id());
        let _cleanup = Cleanup(&name);
        exercise_store(&KeyringStore, &name)
    }
}
