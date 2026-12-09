use std::collections::HashSet;

use super::{
    requirement::Requirement,
    test_case::{TestCase, TestStatus},
};

#[derive(Debug, Default, PartialEq, Eq)]
pub struct OutcomeCounts {
    pub not_run: usize,
    pub pass: usize,
    pub fail: usize,
    pub blocked: usize,
}

#[derive(Debug)]
pub struct CoverageReport {
    pub total_requirements: usize,
    pub covered_requirements: usize,
    pub uncovered: Vec<Requirement>,
    pub total_tests: usize,
    pub outcomes: OutcomeCounts,
}

impl CoverageReport {
    pub fn percentage(&self) -> Option<f64> {
        if self.total_requirements == 0 {
            None
        } else {
            Some(100.0 * self.covered_requirements as f64 / self.total_requirements as f64)
        }
    }
}

pub fn summarize(
    requirements: Vec<Requirement>,
    tests: &[TestCase],
    linked_requirement_ids: impl IntoIterator<Item = i64>,
) -> CoverageReport {
    let linked: HashSet<i64> = linked_requirement_ids.into_iter().collect();
    let total_requirements = requirements.len();
    let uncovered: Vec<_> = requirements
        .into_iter()
        .filter(|requirement| !linked.contains(&requirement.id))
        .collect();
    let mut outcomes = OutcomeCounts::default();
    for test in tests {
        match test.status {
            TestStatus::NotRun => outcomes.not_run += 1,
            TestStatus::Pass => outcomes.pass += 1,
            TestStatus::Fail => outcomes.fail += 1,
            TestStatus::Blocked => outcomes.blocked += 1,
        }
    }
    CoverageReport {
        total_requirements,
        covered_requirements: total_requirements - uncovered.len(),
        uncovered,
        total_tests: tests.len(),
        outcomes,
    }
}
