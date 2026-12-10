use std::path::Path;

use rusqlite::{Connection, TransactionBehavior};

use super::database;
use crate::error::BoxError;

/// Seed an empty workspace atomically. Existing user data is never overwritten.
pub fn seed(connection: &mut Connection) -> rusqlite::Result<bool> {
    let tx = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let occupied: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM requirements) OR EXISTS(SELECT 1 FROM test_cases)",
        [],
        |row| row.get(0),
    )?;
    if occupied {
        tx.commit()?;
        return Ok(false);
    }
    tx.execute_batch(include_str!("../../fixtures/payment_demo.sql"))?;
    tx.commit()?;
    Ok(true)
}

pub fn seed_path(path: &Path) -> Result<bool, BoxError> {
    database::initialize(path)?;
    Ok(seed(&mut database::connect(path)?)?)
}
