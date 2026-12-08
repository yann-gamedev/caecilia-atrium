use rusqlite::{Connection, Result};

pub(crate) fn check_connection_settings(connection: &Connection) -> Result<()> {
    for (name, expected) in [
        ("foreign_keys", 1),
        ("synchronous", 1),
        ("busy_timeout", 5_000),
        ("trusted_schema", 0),
    ] {
        let value: i32 = connection.pragma_query_value(None, name, |row| row.get(0))?;
        assert_eq!(value, expected, "{name}");
    }
    let mode: String = connection.pragma_query_value(None, "journal_mode", |row| row.get(0))?;
    assert_eq!(mode, "wal");
    Ok(())
}

pub(crate) fn write_probe(connection: &Connection, value: i64) -> Result<()> {
    connection.execute("CREATE TABLE spike (value INTEGER NOT NULL)", [])?;
    connection.execute("INSERT INTO spike (value) VALUES (?1)", [value])?;
    Ok(())
}

pub(crate) fn read_probe(connection: &Connection) -> Result<i64> {
    connection.query_row("SELECT value FROM spike", [], |row| row.get(0))
}
