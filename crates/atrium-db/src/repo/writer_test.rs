use rusqlite::{Connection, Result};

pub(crate) fn create_table(connection: &Connection) -> Result<()> {
    connection.execute("CREATE TABLE writes (id INTEGER PRIMARY KEY) STRICT", [])?;
    Ok(())
}

pub(crate) fn insert(connection: &Connection, id: i64) -> Result<()> {
    connection.execute("INSERT INTO writes (id) VALUES (?1)", [id])?;
    Ok(())
}

pub(crate) fn count(connection: &Connection) -> Result<i64> {
    connection.query_row("SELECT count(*) FROM writes", [], |row| row.get(0))
}
