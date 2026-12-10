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

#[cfg(test)]
mod tests {
    use super::*;

    fn requirement(id: i64, criticality: u8) -> ImpactEntry {
        ImpactEntry {
            requirement: Requirement {
                id,
                code: format!("R{id}"),
                title: "Payment".into(),
                description: "Validate payment".into(),
                criticality,
            },
            changed: true,
            path: vec![format!("R{id}")],
        }
    }

    fn test(id: i64, status: TestStatus) -> TestCase {
        TestCase {
            id,
            code: format!("T{id:02}"),
            title: "Payment test".into(),
            steps: "Enter card".into(),
            expected_result: "Approved".into(),
            status,
        }
    }

    fn link(requirement_id: i64, test_case_id: i64) -> TestAssociation {
        TestAssociation {
            requirement_id,
            test_case_id,
        }
    }

    fn ids(plan: &RegressionPlan) -> Vec<i64> {
        plan.tests.iter().map(|row| row.test_case.id).collect()
    }

    #[test]
    fn shared_tests_appear_once_with_all_affected_codes() {
        let plan = rank(
            &[requirement(1, 2), requirement(2, 3)],
            &[test(1, TestStatus::Pass), test(2, TestStatus::Fail)],
            &[link(2, 1), link(1, 1), link(1, 1), link(99, 2)],
        );
        assert_eq!(ids(&plan), vec![1]);
        assert_eq!(plan.tests[0].affected_codes, vec!["R1", "R2"]);
        assert_eq!(plan.tests[0].max_criticality, 3);
        assert!(plan.gaps.is_empty());
    }

    #[test]
    fn criticality_takes_precedence_over_status() {
        let plan = rank(
            &[requirement(1, 3), requirement(2, 2)],
            &[test(1, TestStatus::Pass), test(2, TestStatus::Fail)],
            &[link(1, 1), link(2, 2)],
        );
        assert_eq!(ids(&plan), vec![1, 2]);
    }

    #[test]
    fn equal_criticality_orders_all_statuses_then_code() {
        let tests = [
            test(4, TestStatus::NotRun),
            test(5, TestStatus::Pass),
            test(2, TestStatus::Fail),
            test(3, TestStatus::Blocked),
            test(1, TestStatus::Fail),
        ];
        let links: Vec<_> = tests.iter().map(|test| link(1, test.id)).collect();
        let plan = rank(&[requirement(1, 2)], &tests, &links);
        assert_eq!(ids(&plan), vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn unaffected_links_do_not_contribute_to_rank() {
        let plan = rank(
            &[requirement(1, 1), requirement(2, 2)],
            &[test(1, TestStatus::Fail), test(2, TestStatus::Pass)],
            &[link(1, 1), link(99, 1), link(2, 2)],
        );
        assert_eq!(ids(&plan), vec![2, 1]);
        assert_eq!(plan.tests[1].max_criticality, 1);
        assert_eq!(plan.tests[1].affected_codes, vec!["R1"]);
    }

    #[test]
    fn missing_tests_do_not_hide_coverage_gaps() {
        let plan = rank(&[requirement(2, 1), requirement(1, 3)], &[], &[link(1, 99)]);
        assert!(plan.tests.is_empty());
        assert_eq!(
            plan.gaps.iter().map(|gap| gap.id).collect::<Vec<_>>(),
            vec![1, 2]
        );
        assert_eq!(rank(&[], &[], &[]), RegressionPlan::default());
    }

    #[test]
    fn ranking_and_gaps_are_independent_of_input_order() {
        let mut affected = [requirement(3, 3), requirement(1, 2), requirement(2, 2)];
        let mut tests = [test(2, TestStatus::Fail), test(1, TestStatus::Fail)];
        let mut links = [link(2, 2), link(1, 1), link(2, 1)];
        let expected = rank(&affected, &tests, &links);
        affected.reverse();
        tests.reverse();
        links.reverse();
        assert_eq!(rank(&affected, &tests, &links), expected);
        assert_eq!(ids(&expected), vec![1, 2]);
        assert_eq!(expected.gaps[0].id, 3);
    }
}
