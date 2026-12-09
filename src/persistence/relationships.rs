use rusqlite::{Connection, params};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestLink {
    pub requirement_id: i64,
    pub test_case_id: i64,
    pub requirement_code: String,
    pub test_case_code: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dependency {
    pub dependent_id: i64,
    pub prerequisite_id: i64,
    pub dependent_code: String,
    pub prerequisite_code: String,
}

pub fn list_test_links(connection: &Connection) -> rusqlite::Result<Vec<TestLink>> {
    let mut statement = connection.prepare(
        "SELECT r.id, t.id, r.code, t.code FROM requirement_test_links l
         JOIN requirements r ON r.id = l.requirement_id
         JOIN test_cases t ON t.id = l.test_case_id ORDER BY r.code, t.code",
    )?;
    statement
        .query_map([], |row| {
            Ok(TestLink {
                requirement_id: row.get(0)?,
                test_case_id: row.get(1)?,
                requirement_code: row.get(2)?,
                test_case_code: row.get(3)?,
            })
        })?
        .collect()
}

pub fn list_dependencies(connection: &Connection) -> rusqlite::Result<Vec<Dependency>> {
    let mut statement = connection.prepare(
        "SELECT d.id, p.id, d.code, p.code FROM requirement_dependencies l
         JOIN requirements d ON d.id = l.dependent_id
         JOIN requirements p ON p.id = l.prerequisite_id ORDER BY d.code, p.code",
    )?;
    statement
        .query_map([], |row| {
            Ok(Dependency {
                dependent_id: row.get(0)?,
                prerequisite_id: row.get(1)?,
                dependent_code: row.get(2)?,
                prerequisite_code: row.get(3)?,
            })
        })?
        .collect()
}

pub fn link_test(
    connection: &Connection,
    requirement_id: i64,
    test_case_id: i64,
) -> rusqlite::Result<()> {
    connection.execute(
        "INSERT INTO requirement_test_links (requirement_id, test_case_id) VALUES (?1, ?2)",
        params![requirement_id, test_case_id],
    )?;
    Ok(())
}

pub fn unlink_test(
    connection: &Connection,
    requirement_id: i64,
    test_case_id: i64,
) -> rusqlite::Result<bool> {
    Ok(connection.execute(
        "DELETE FROM requirement_test_links WHERE requirement_id = ?1 AND test_case_id = ?2",
        params![requirement_id, test_case_id],
    )? == 1)
}

pub fn add_dependency(
    connection: &Connection,
    dependent_id: i64,
    prerequisite_id: i64,
) -> rusqlite::Result<()> {
    connection.execute(
        "INSERT INTO requirement_dependencies (dependent_id, prerequisite_id) VALUES (?1, ?2)",
        params![dependent_id, prerequisite_id],
    )?;
    Ok(())
}

pub fn remove_dependency(
    connection: &Connection,
    dependent_id: i64,
    prerequisite_id: i64,
) -> rusqlite::Result<bool> {
    Ok(connection.execute(
        "DELETE FROM requirement_dependencies WHERE dependent_id = ?1 AND prerequisite_id = ?2",
        params![dependent_id, prerequisite_id],
    )? == 1)
}
