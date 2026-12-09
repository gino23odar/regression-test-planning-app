use std::collections::{HashMap, HashSet, VecDeque};

use super::requirement::Requirement;

/// A stored dependency means that dependent_id depends on prerequisite_id.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DependencyEdge {
    pub dependent_id: i64,
    pub prerequisite_id: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImpactEntry {
    pub requirement: Requirement,
    pub changed: bool,
    pub path: Vec<String>,
}

impl ImpactEntry {
    pub fn path_text(&self) -> String {
        self.path.join(" → ")
    }
}

/// Multi-source BFS over the reverse dependency graph. The first discovery
/// determines the shortest explanatory path. Code order makes ties stable.
pub fn analyze(
    requirements: &[Requirement],
    dependencies: &[DependencyEdge],
    changed_ids: &[i64],
) -> Result<Vec<ImpactEntry>, &'static str> {
    if changed_ids.is_empty() {
        return Err("Select at least one changed requirement.");
    }
    let mut ordered: Vec<_> = requirements.iter().collect();
    ordered.sort_by(|a, b| a.code.cmp(&b.code).then_with(|| a.id.cmp(&b.id)));
    let index: HashMap<_, _> = ordered
        .iter()
        .enumerate()
        .map(|(position, requirement)| (requirement.id, position))
        .collect();
    let changed: HashSet<_> = changed_ids.iter().copied().collect();
    if changed.iter().any(|id| !index.contains_key(id)) {
        return Err("A selected requirement no longer exists.");
    }
    let mut neighbours = vec![Vec::new(); ordered.len()];
    for edge in dependencies {
        let (Some(&dependent), Some(&prerequisite)) = (
            index.get(&edge.dependent_id),
            index.get(&edge.prerequisite_id),
        ) else {
            return Err("A dependency references a missing requirement.");
        };
        neighbours[prerequisite].push(dependent);
    }
    for adjacent in &mut neighbours {
        adjacent.sort_unstable();
        adjacent.dedup();
    }
    let mut visited = vec![false; ordered.len()];
    let mut parent = vec![None; ordered.len()];
    let mut queue = VecDeque::new();
    for (position, requirement) in ordered.iter().enumerate() {
        if changed.contains(&requirement.id) {
            visited[position] = true;
            queue.push_back(position);
        }
    }
    while let Some(current) = queue.pop_front() {
        for &next in &neighbours[current] {
            if !visited[next] {
                visited[next] = true;
                parent[next] = Some(current);
                queue.push_back(next);
            }
        }
    }
    let mut entries = Vec::new();
    for (position, requirement) in ordered.iter().enumerate() {
        if !visited[position] {
            continue;
        }
        let mut path = vec![requirement.code.clone()];
        let mut previous = parent[position];
        while let Some(ancestor) = previous {
            path.push(ordered[ancestor].code.clone());
            previous = parent[ancestor];
        }
        path.reverse();
        entries.push(ImpactEntry {
            requirement: (**requirement).clone(),
            changed: changed.contains(&requirement.id),
            path,
        });
    }
    Ok(entries)
}
