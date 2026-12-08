//! Membuka koneksi SQLCipher menggunakan kunci biner.

use std::path::Path;

use rusqlite::{Connection, Result};
use zeroize::Zeroizing;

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
