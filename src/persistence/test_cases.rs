use crate::domain::test_case::{TestCase, TestCaseInput, TestStatus};
use rusqlite::{Connection, OptionalExtension, Row, params, types::Type};

fn read(row: &Row<'_>) -> rusqlite::Result<TestCase> {
    let raw: String = row.get(5)?;
    let status = TestStatus::parse(&raw).map_err(|message| {
        rusqlite::Error::FromSqlConversionFailure(
            5,
            Type::Text,
            std::io::Error::new(std::io::ErrorKind::InvalidData, message).into(),
        )
    })?;
    Ok(TestCase {
        id: row.get(0)?,
        code: row.get(1)?,
        title: row.get(2)?,
        steps: row.get(3)?,
        expected_result: row.get(4)?,
        status,
    })
}

pub fn list(connection: &Connection) -> rusqlite::Result<Vec<TestCase>> {
    let mut statement = connection.prepare(
        "SELECT id, code, title, steps, expected_result, status FROM test_cases ORDER BY code",
    )?;
    statement.query_map([], read)?.collect()
}

pub fn get(connection: &Connection, id: i64) -> rusqlite::Result<Option<TestCase>> {
    connection
        .query_row(
            "SELECT id, code, title, steps, expected_result, status FROM test_cases WHERE id = ?1",
            [id],
            read,
        )
        .optional()
}

pub fn create(connection: &Connection, input: &TestCaseInput) -> rusqlite::Result<i64> {
    connection.execute("INSERT INTO test_cases (code, title, steps, expected_result, status) VALUES (?1, ?2, ?3, ?4, ?5)", params![input.code, input.title, input.steps, input.expected_result, input.status.as_str()])?;
    Ok(connection.last_insert_rowid())
}

pub fn update(connection: &Connection, id: i64, input: &TestCaseInput) -> rusqlite::Result<bool> {
    let count = connection.execute("UPDATE test_cases SET code = ?1, title = ?2, steps = ?3, expected_result = ?4, status = ?5 WHERE id = ?6", params![input.code, input.title, input.steps, input.expected_result, input.status.as_str(), id])?;
    Ok(count == 1)
}

pub fn delete(connection: &Connection, id: i64) -> rusqlite::Result<bool> {
    Ok(connection.execute("DELETE FROM test_cases WHERE id = ?1", [id])? == 1)
}
