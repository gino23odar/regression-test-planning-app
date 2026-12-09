use rusqlite::Connection;

use super::{relationships, requirements};
use crate::domain::{impact::DependencyEdge, requirement::Requirement};

pub struct ImpactData {
    pub requirements: Vec<Requirement>,
    pub dependencies: Vec<DependencyEdge>,
}

pub fn load(connection: &Connection) -> rusqlite::Result<ImpactData> {
    let tx = connection.unchecked_transaction()?;
    let requirements = requirements::list(&tx)?;
    let dependencies = relationships::list_dependencies(&tx)?
        .into_iter()
        .map(|edge| DependencyEdge {
            dependent_id: edge.dependent_id,
            prerequisite_id: edge.prerequisite_id,
        })
        .collect();
    tx.commit()?;
    Ok(ImpactData {
        requirements,
        dependencies,
    })
}
