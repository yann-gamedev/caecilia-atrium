use rusqlite::{Connection, Result};

pub(crate) fn write_probe(connection: &Connection, value: i64) -> Result<()> {
    connection.execute("CREATE TABLE spike (value INTEGER NOT NULL)", [])?;
    connection.execute("INSERT INTO spike (value) VALUES (?1)", [value])?;
    Ok(())
}

pub(crate) fn read_probe(connection: &Connection) -> Result<i64> {
    connection.query_row("SELECT value FROM spike", [], |row| row.get(0))
}
