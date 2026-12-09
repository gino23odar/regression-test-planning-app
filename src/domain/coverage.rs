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

#[cfg(test)]
mod tests {
    use super::*;

    fn requirements(n: i64) -> Vec<Requirement> {
        (1..=n)
            .map(|id| Requirement {
                id,
                code: format!("R{id}"),
                title: "Payment".into(),
                description: "Validate payment".into(),
                criticality: 3,
            })
            .collect()
    }

    fn test_case(id: i64, status: TestStatus) -> TestCase {
        TestCase {
            id,
            code: format!("T{id}"),
            title: "Payment test".into(),
            steps: "Enter card".into(),
            expected_result: "Approved".into(),
            status,
        }
    }

    #[test]
    fn empty_requirements_have_no_percentage() {
        let report = summarize(vec![], &[test_case(1, TestStatus::Pass)], []);
        assert_eq!(report.percentage(), None);
        assert!(report.uncovered.is_empty());
        assert_eq!(report.total_tests, 1);
    }

    #[test]
    fn no_links_means_zero_coverage() {
        let report = summarize(requirements(4), &[], []);
        assert_eq!(report.percentage(), Some(0.0));
        assert_eq!(report.uncovered.len(), 4);
    }

    #[test]
    fn repeated_links_count_only_once() {
        let report = summarize(requirements(4), &[], [1, 1, 2, 3]);
        assert_eq!(report.percentage(), Some(75.0));
        assert_eq!(report.covered_requirements, 3);
        assert_eq!(report.uncovered[0].id, 4);
    }

    #[test]
    fn all_requirements_covered() {
        let report = summarize(requirements(2), &[], [1, 2]);
        assert_eq!(report.percentage(), Some(100.0));
        assert!(report.uncovered.is_empty());
    }

    #[test]
    fn outcomes_are_independent_of_coverage() {
        let tests = [
            test_case(1, TestStatus::NotRun),
            test_case(2, TestStatus::Pass),
            test_case(3, TestStatus::Fail),
            test_case(4, TestStatus::Blocked),
        ];
        let report = summarize(requirements(2), &tests, [1, 999]);
        assert_eq!(report.percentage(), Some(50.0));
        assert_eq!(report.total_tests, 4);
        assert_eq!(
            report.outcomes,
            OutcomeCounts {
                not_run: 1,
                pass: 1,
                fail: 1,
                blocked: 1
            }
        );
    }
}
