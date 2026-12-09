use std::{fs, io, path::Path, time::Duration};

use rusqlite::{Connection, TransactionBehavior};

use crate::error::BoxError;

pub fn connect(path: &Path) -> rusqlite::Result<Connection> {
    let connection = Connection::open(path)?;
    connection.pragma_update(None, "foreign_keys", "ON")?;
    connection.busy_timeout(Duration::from_secs(5))?;
    Ok(connection)
}

pub fn initialize(path: &Path) -> Result<(), BoxError> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent)?;
    }
    let mut connection = connect(path)?;
    let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let version: i64 = tx.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    let migrations = [
        include_str!("../../migrations/001_requirements.sql"),
        include_str!("../../migrations/002_test_cases.sql"),
        include_str!("../../migrations/003_relationships.sql"),
    ];
    let latest = migrations.len() as i64;
    if !(0..=latest).contains(&version) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("Unsupported database schema version: {version}"),
        )
        .into());
    }
    for (index, sql) in migrations.iter().enumerate().skip(version as usize) {
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", (index + 1) as i64)?;
    }
    tx.commit()?;
    Ok(())
}
