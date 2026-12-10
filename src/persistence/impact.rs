use rusqlite::Connection;

use super::{relationships, requirements};
use crate::domain::{impact::DependencyEdge, requirement::Requirement};

pub struct ImpactData {
    pub requirements: Vec<Requirement>,
    pub dependencies: Vec<DependencyEdge>,
}

// Reuse the same graph loader inside larger read transactions
pub(super) fn read_graph(connection: &Connection) -> rusqlite::Result<ImpactData> {
    let requirements = requirements::list(connection)?;
    let dependencies = relationships::list_dependencies(connection)?
        .into_iter()
        .map(|edge| DependencyEdge {
            dependent_id: edge.dependent_id,
            prerequisite_id: edge.prerequisite_id,
        })
        .collect();
    Ok(ImpactData {
        requirements,
        dependencies,
    })
}

pub fn load(connection: &Connection) -> rusqlite::Result<ImpactData> {
    let tx = connection.unchecked_transaction()?;
    let data = read_graph(&tx)?;
    tx.commit()?;
    Ok(data)
}
