use rusqlite::Connection;

use super::{
    impact::{ImpactData, read_graph},
    relationships, test_cases,
};
use crate::domain::{regression::TestAssociation, test_case::TestCase};

pub struct RegressionData {
    pub graph: ImpactData,
    pub tests: Vec<TestCase>,
    pub links: Vec<TestAssociation>,
}

pub fn load(connection: &Connection) -> rusqlite::Result<RegressionData> {
    let tx = connection.unchecked_transaction()?;
    let graph = read_graph(&tx)?;
    let tests = test_cases::list(&tx)?;
    let links = relationships::list_test_links(&tx)?
        .into_iter()
        .map(|link| TestAssociation {
            requirement_id: link.requirement_id,
            test_case_id: link.test_case_id,
        })
        .collect();
    tx.commit()?;
    Ok(RegressionData {
        graph,
        tests,
        links,
    })
}
