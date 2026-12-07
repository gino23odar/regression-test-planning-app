use std::{fs, path::Path, time::Duration};

use rusqlite::Connection;

use crate::error::BoxError;

/// Open a new SQLite connection. Run this synchronous operation on a blocking thread when called by an asynchronous HTTP handler
pub fn connect(path: &Path) -> rusqlite::Result<Connection> {
    let connection = Connection::open(path)?;
    // SQLite foreign-key enforcement is configured per connection
    connection.pragma_update(None, "foreign_keys", "ON")?;
    connection.busy_timeout(Duration::from_secs(5))?;
    Ok(connection)
}

/// Check that the database can be opened before accepting HTTP requests
/// Business tables and versioned migrations will be introduced later
pub fn initialize(path: &Path) -> Result<(), BoxError> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)?;
    }
    let connection = connect(path)?;
    let _: i64 = connection.query_row("SELECT 1", [], |row| row.get(0))?;
    Ok(())
}
