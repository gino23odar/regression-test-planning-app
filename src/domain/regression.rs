use std::collections::{HashMap, HashSet};

use super::{
    impact::ImpactEntry,
    requirement::Requirement,
    test_case::{TestCase, TestStatus},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TestAssociation {
    pub requirement_id: i64,
    pub test_case_id: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RankedTest {
    pub test_case: TestCase,
    pub max_criticality: u8,
    pub affected_codes: Vec<String>,
}

impl RankedTest {
    pub fn affected_text(&self) -> String {
        self.affected_codes.join(", ")
    }

    pub fn reason(&self) -> String {
        format!(
            "Maximum affected criticality: {}; latest outcome: {}; code: {}",
            self.max_criticality, self.test_case.status, self.test_case.code
        )
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct RegressionPlan {
    pub tests: Vec<RankedTest>,
    pub gaps: Vec<Requirement>,
}

fn status_priority(status: TestStatus) -> u8 {
    match status {
        TestStatus::Fail => 0,
        TestStatus::Blocked => 1,
        TestStatus::NotRun => 2,
        TestStatus::Pass => 3,
    }
}

/// Rank tests linked to the affected set, without depending on HTTP or SQL
pub fn rank(
    affected: &[ImpactEntry],
    tests: &[TestCase],
    links: &[TestAssociation],
) -> RegressionPlan {
    let requirements: HashMap<_, _> = affected
        .iter()
        .map(|entry| (entry.requirement.id, &entry.requirement))
        .collect();
    let known_tests: HashSet<_> = tests.iter().map(|test| test.id).collect();
    let mut grouped: HashMap<i64, HashSet<i64>> = HashMap::new();
    let mut covered = HashSet::new();
    for link in links {
        if requirements.contains_key(&link.requirement_id)
            && known_tests.contains(&link.test_case_id)
        {
            grouped
                .entry(link.test_case_id)
                .or_default()
                .insert(link.requirement_id);
            covered.insert(link.requirement_id);
        }
    }
    let mut ranked: Vec<_> = tests
        .iter()
        .filter_map(|test| {
            let ids = grouped.remove(&test.id)?;
            let mut matched: Vec<_> = ids
                .iter()
                .filter_map(|id| requirements.get(id).copied())
                .collect();
            let max_criticality = matched
                .iter()
                .map(|requirement| requirement.criticality)
                .max()?;
            matched.sort_by(|a, b| a.code.cmp(&b.code).then_with(|| a.id.cmp(&b.id)));
            Some(RankedTest {
                test_case: test.clone(),
                max_criticality,
                affected_codes: matched
                    .into_iter()
                    .map(|requirement| requirement.code.clone())
                    .collect(),
            })
        })
        .collect();
    ranked.sort_by(|a, b| {
        b.max_criticality
            .cmp(&a.max_criticality)
            .then_with(|| {
                status_priority(a.test_case.status).cmp(&status_priority(b.test_case.status))
            })
            .then_with(|| a.test_case.code.cmp(&b.test_case.code))
            .then_with(|| a.test_case.id.cmp(&b.test_case.id))
    });
    let mut gaps: Vec<_> = requirements
        .values()
        .filter(|requirement| !covered.contains(&requirement.id))
        .map(|requirement| (**requirement).clone())
        .collect::<Vec<Requirement>>();
    gaps.sort_by(|a, b| a.code.cmp(&b.code).then_with(|| a.id.cmp(&b.id)));
    RegressionPlan {
        tests: ranked,
        gaps,
    }
}
