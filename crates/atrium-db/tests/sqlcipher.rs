use std::{
    fs::File,
    io::Read,
    time::{Duration, Instant},
};

use atrium_db::connection::{load_or_create_key, open_encrypted};
use atrium_secrets::MemoryStore;

#[path = "../src/repo/sqlcipher_test_fixture.rs"]
mod fixture;

#[test]
fn each_encrypted_connection_has_the_application_settings() -> Result<(), Box<dyn std::error::Error>>
{
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("configured.db");
    let store = MemoryStore::default();
    let key = load_or_create_key(&store)?;
    let writer = open_encrypted(&path, key.as_bytes().try_into()?)?;
    let reader_key = load_or_create_key(&store)?;
    let reader = open_encrypted(&path, reader_key.as_bytes().try_into()?)?;

    for connection in [&writer, &reader] {
        fixture::check_connection_settings(connection)?;
    }
    Ok(())
}

#[test]
fn encrypted_database_reopens_only_with_the_correct_key() -> Result<(), Box<dyn std::error::Error>>
{
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("spike.db");
    let key = [0x42; 32];
    let wrong_key = [0x13; 32];
    let start = Instant::now();
    let connection = open_encrypted(&path, &key)?;
    let create_time = start.elapsed();
    fixture::write_probe(&connection, 42)?;
    connection.close().map_err(|(_, error)| error)?;

    let mut header = [0; 16];
    File::open(&path)?.read_exact(&mut header)?;
    assert_ne!(&header, b"SQLite format 3\0");
    assert!(open_encrypted(&path, &wrong_key).is_err());

    let mut samples = [Duration::ZERO; 21];
    for elapsed in &mut samples {
        let start = Instant::now();
        let connection = open_encrypted(&path, &key)?;
        *elapsed = start.elapsed();
        assert_eq!(fixture::read_probe(&connection)?, 42);
    }
    samples.sort_unstable();
    eprintln!(
        "open_encrypted create={create_time:?}; reopen median={:?} ({} samples)",
        samples[samples.len() / 2],
        samples.len()
    );
    Ok(())
}
