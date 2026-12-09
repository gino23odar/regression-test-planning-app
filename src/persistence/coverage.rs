use rusqlite::Connection;

use super::{requirements, test_cases};
use crate::domain::{requirement::Requirement, test_case::TestCase};

pub struct CoverageData {
    pub requirements: Vec<Requirement>,
    pub test_cases: Vec<TestCase>,
    pub linked_requirement_ids: Vec<i64>,
}

pub fn load(connection: &Connection) -> rusqlite::Result<CoverageData> {
    let tx = connection.unchecked_transaction()?;
    let requirements = requirements::list(&tx)?;
    let test_cases = test_cases::list(&tx)?;
    let linked_requirement_ids = {
        let mut statement =
            tx.prepare("SELECT DISTINCT requirement_id FROM requirement_test_links")?;
        statement
            .query_map([], |row| row.get(0))?
            .collect::<rusqlite::Result<Vec<i64>>>()?
    };
    tx.commit()?;
    Ok(CoverageData {
        requirements,
        test_cases,
        linked_requirement_ids,
    })
}
