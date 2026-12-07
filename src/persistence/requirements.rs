use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::domain::requirement::{Requirement, RequirementInput};

fn read(row: &Row<'_>) -> rusqlite::Result<Requirement> {
    Ok(Requirement {
        id: row.get(0)?,
        code: row.get(1)?,
        title: row.get(2)?,
        description: row.get(3)?,
        criticality: row.get(4)?,
    })
}

pub fn list(connection: &Connection) -> rusqlite::Result<Vec<Requirement>> {
    let mut statement = connection.prepare(
        "SELECT id, code, title, description, criticality FROM requirements ORDER BY code",
    )?;
    statement.query_map([], read)?.collect()
}

pub fn get(connection: &Connection, id: i64) -> rusqlite::Result<Option<Requirement>> {
    connection
        .query_row(
            "SELECT id, code, title, description, criticality FROM requirements WHERE id = ?1",
            [id],
            read,
        )
        .optional()
}

pub fn create(connection: &Connection, input: &RequirementInput) -> rusqlite::Result<i64> {
    connection.execute(
        "INSERT INTO requirements (code, title, description, criticality) VALUES (?1, ?2, ?3, ?4)",
        params![
            input.code,
            input.title,
            input.description,
            input.criticality
        ],
    )?;
    Ok(connection.last_insert_rowid())
}

pub fn update(
    connection: &Connection,
    id: i64,
    input: &RequirementInput,
) -> rusqlite::Result<bool> {
    let count = connection.execute("UPDATE requirements SET code = ?1, title = ?2, description = ?3, criticality = ?4 WHERE id = ?5", params![input.code, input.title, input.description, input.criticality, id])?;
    Ok(count == 1)
}

pub fn delete(connection: &Connection, id: i64) -> rusqlite::Result<bool> {
    Ok(connection.execute("DELETE FROM requirements WHERE id = ?1", [id])? == 1)
}
