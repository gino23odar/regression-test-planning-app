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

#[cfg(test)]
mod tests {
    use super::*;

    fn requirements() -> Vec<Requirement> {
        ["A", "B", "C", "D", "E"]
            .into_iter()
            .enumerate()
            .map(|(i, code)| Requirement {
                id: i as i64 + 1,
                code: code.into(),
                title: format!("Requirement {code}"),
                description: "Payment workflow".into(),
                criticality: 2,
            })
            .collect()
    }

    fn edge(prerequisite_id: i64, dependent_id: i64) -> DependencyEdge {
        DependencyEdge {
            dependent_id,
            prerequisite_id,
        }
    }

    fn ids(entries: &[ImpactEntry]) -> Vec<i64> {
        entries.iter().map(|entry| entry.requirement.id).collect()
    }

    #[test]
    fn follows_dependents_not_prerequisites() {
        let reqs = requirements();
        let edges = [edge(1, 2), edge(2, 3)];
        let report = analyze(&reqs, &edges, &[1]).unwrap();
        assert_eq!(ids(&report), vec![1, 2, 3]);
        assert_eq!(report[2].path_text(), "A → B → C");
        assert_eq!(ids(&analyze(&reqs, &edges, &[3]).unwrap()), vec![3]);
    }

    #[test]
    fn cycles_terminate_without_duplicates() {
        let report = analyze(&requirements(), &[edge(1, 2), edge(2, 1)], &[1]).unwrap();
        assert_eq!(ids(&report), vec![1, 2]);
        assert_eq!(report[1].path_text(), "A → B");
    }

    #[test]
    fn diamond_path_is_stable() {
        let mut reqs = requirements();
        let mut edges = [edge(1, 3), edge(3, 4), edge(1, 2), edge(2, 4)];
        let first = analyze(&reqs, &edges, &[1]).unwrap();
        reqs.reverse();
        edges.reverse();
        let second = analyze(&reqs, &edges, &[1]).unwrap();
        assert_eq!(first, second);
        assert_eq!(first[3].path_text(), "A → B → D");
    }

    #[test]
    fn multiple_roots_are_each_changed() {
        let report = analyze(
            &requirements(),
            &[edge(1, 2), edge(2, 3), edge(5, 3)],
            &[5, 2, 1, 2],
        )
        .unwrap();
        assert_eq!(ids(&report), vec![1, 2, 3, 5]);
        assert_eq!(report[1].path_text(), "B");
        assert!(report[1].changed);
        assert_eq!(report[2].path_text(), "B → C");
        assert!(!report[2].changed);
    }

    #[test]
    fn direct_path_wins_over_longer_path() {
        let report = analyze(&requirements(), &[edge(1, 2), edge(2, 4), edge(1, 4)], &[1]).unwrap();
        assert_eq!(report[2].path_text(), "A → D");
    }

    #[test]
    fn rejects_invalid_selections_and_graph() {
        let reqs = requirements();
        assert!(analyze(&reqs, &[], &[]).is_err());
        assert!(analyze(&reqs, &[], &[99]).is_err());
        assert!(analyze(&reqs, &[edge(1, 99)], &[1]).is_err());
    }

    #[test]
    fn isolated_root_is_included() {
        let report = analyze(&requirements(), &[edge(1, 2)], &[5]).unwrap();
        assert_eq!(ids(&report), vec![5]);
        assert!(report[0].changed);
        assert_eq!(report[0].path_text(), "E");
    }
}
