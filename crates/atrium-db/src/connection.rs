//! Membuka koneksi SQLCipher menggunakan kunci biner.

use std::{path::Path, sync::Mutex};

use atrium_secrets::{SecretBytes, SecretStore, SecretStoreError};
use rusqlite::{Connection, Result};
use thiserror::Error;
use zeroize::Zeroizing;

pub use crate::repo::configure;

const DB_KEY_NAME: &str = "db-key";
const DB_KEY_BYTES: usize = 32;
static KEY_INITIALIZATION: Mutex<()> = Mutex::new(());

/// Kegagalan memperoleh kunci database.
#[derive(Debug, Error)]
pub enum KeyError {
    #[error(transparent)]
    Store(#[from] SecretStoreError),
    #[error("Panjang kunci database harus 32 byte")]
    InvalidLength,
    #[error("Generator acak sistem gagal membuat kunci database")]
    RandomnessUnavailable,
    #[error("Inisialisasi kunci database tidak tersedia")]
    InitializationUnavailable,
}

/// Baca kunci database yang tersimpan atau simpan kunci baru dari RNG OS.
///
/// # Errors
/// Mengembalikan error jika penyimpanan atau RNG gagal, atau panjang kunci lama salah.
pub fn load_or_create_key(store: &dyn SecretStore) -> std::result::Result<SecretBytes, KeyError> {
    // Cegah dua pemanggil dalam proses aplikasi membuat kunci yang berbeda.
    let _initialization = KEY_INITIALIZATION
        .lock()
        .map_err(|_| KeyError::InitializationUnavailable)?;

    if let Some(key) = store.get(DB_KEY_NAME)? {
        if key.as_bytes().len() != DB_KEY_BYTES {
            return Err(KeyError::InvalidLength);
        }
        return Ok(key);
    }

    let mut bytes = Zeroizing::new([0; DB_KEY_BYTES]);
    getrandom::fill(&mut bytes[..]).map_err(|_| KeyError::RandomnessUnavailable)?;
    let key = SecretBytes::new(bytes.to_vec());
    store.set(DB_KEY_NAME, &key)?;
    Ok(key)
}

/// Membuka atau membuat database terenkripsi dengan kunci 32 byte.
///
/// # Errors
///
/// Gagal jika file tidak dapat dibuka, SQLCipher menolak kunci, atau skema
/// database tidak dapat dibaca dengan kunci tersebut.
pub fn open_encrypted(path: impl AsRef<Path>, key: &[u8; 32]) -> Result<Connection> {
    let connection = Connection::open(path)?;
    apply_key(&connection, key)?;
    crate::repo::verify_schema(&connection)?;
    configure(&connection)?;
    Ok(connection)
}

fn apply_key(connection: &Connection, key: &[u8; 32]) -> Result<()> {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut raw_key = Zeroizing::new([0_u8; 67]);
    raw_key[0] = b'x';
    raw_key[1] = b'\'';
    let (hex_pairs, _) = raw_key[2..66].as_chunks_mut::<2>();
    for (&byte, hex) in key.iter().zip(hex_pairs) {
        hex[0] = HEX[usize::from(byte >> 4)];
        hex[1] = HEX[usize::from(byte & 0x0f)];
    }
    raw_key[66] = b'\'';

    // SQLCipher mengenali format x'<64 hex>' lewat API biner seperti pada PRAGMA key.
    connection.key(Some("main"), &raw_key[..], false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use atrium_secrets::MemoryStore;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[derive(Default)]
    struct CountingStore {
        memory: MemoryStore,
        writes: AtomicUsize,
    }

    impl SecretStore for CountingStore {
        fn get(&self, name: &str) -> atrium_secrets::Result<Option<SecretBytes>> {
            self.memory.get(name)
        }

        fn set(&self, name: &str, secret: &SecretBytes) -> atrium_secrets::Result<()> {
            self.writes.fetch_add(1, Ordering::Relaxed);
            self.memory.set(name, secret)
        }

        fn delete(&self, name: &str) -> atrium_secrets::Result<()> {
            self.memory.delete(name)
        }
    }

    #[test]
    fn concurrent_calls_create_only_one_key() -> std::result::Result<(), KeyError> {
        let store = CountingStore::default();
        let (first, second) = std::thread::scope(|scope| {
            let first = scope.spawn(|| load_or_create_key(&store));
            let second = scope.spawn(|| load_or_create_key(&store));
            (
                first.join().expect("first caller"),
                second.join().expect("second caller"),
            )
        });
        let (first, second) = (first?, second?);
        assert_eq!(first.as_bytes().len(), 32);
        assert!(first.as_bytes() == second.as_bytes());
        assert_eq!(store.writes.load(Ordering::Relaxed), 1);
        Ok(())
    }

    #[test]
    fn invalid_stored_key_is_not_replaced() -> atrium_secrets::Result<()> {
        let store = MemoryStore::default();
        store.set("db-key", &SecretBytes::new(vec![1, 2, 3]))?;
        assert!(matches!(
            load_or_create_key(&store),
            Err(KeyError::InvalidLength)
        ));
        assert_eq!(
            store.get("db-key")?.as_ref().map(SecretBytes::as_bytes),
            Some(&[1, 2, 3][..])
        );
        Ok(())
    }
}
