use super::{impact::ImpactEntry, regression::RegressionPlan};
use std::fmt::Write;

/// Protect spreadsheet consumers from common formula prefixes in user text
fn spreadsheet_text(value: &str) -> String {
    let leading_control = value
        .chars()
        .next()
        .is_some_and(|ch| matches!(ch, '\t' | '\r' | '\n'));
    let formula = value
        .trim_start()
        .chars()
        .next()
        .is_some_and(|ch| matches!(ch, '=' | '+' | '-' | '@' | '＝' | '＋' | '－' | '＠'));
    if leading_control || formula {
        format!("'{value}")
    } else {
        value.to_owned()
    }
}

fn row(csv: &mut String, fields: &[&str]) {
    for (index, field) in fields.iter().enumerate() {
        if index != 0 {
            csv.push(',');
        }
        csv.push('"');
        csv.push_str(&spreadsheet_text(field).replace('"', "\"\""));
        csv.push('"');
    }
    csv.push_str("\r\n");
}

/// Serialize the very same plan and affected entries rendered in the page
pub fn serialize(plan: &RegressionPlan, entries: &[ImpactEntry]) -> String {
    let mut csv = String::new();
    row(
        &mut csv,
        &[
            "kind",
            "rank",
            "code",
            "title",
            "criticality",
            "status",
            "affected_requirements",
            "reason",
            "classification",
            "impact_path",
        ],
    );
    for (index, test) in plan.tests.iter().enumerate() {
        row(
            &mut csv,
            &[
                "test",
                &(index + 1).to_string(),
                &test.test_case.code,
                &test.test_case.title,
                &test.max_criticality.to_string(),
                test.test_case.status.as_str(),
                &test.affected_text(),
                &test.reason(),
                "",
                "",
            ],
        );
    }
    for gap in &plan.gaps {
        row(
            &mut csv,
            &[
                "gap",
                "",
                &gap.code,
                &gap.title,
                &gap.criticality.to_string(),
                "",
                "",
                "No associated test",
                "",
                "",
            ],
        );
    }
    for entry in entries {
        row(
            &mut csv,
            &[
                "affected",
                "",
                &entry.requirement.code,
                &entry.requirement.title,
                &entry.requirement.criticality.to_string(),
                "",
                "",
                "",
                if entry.changed {
                    "Changed"
                } else {
                    "Dependent"
                },
                &entry.path_text(),
            ],
        );
    }
    csv
}

/// The download contains the rendered snapshot; it never re-queries the database
pub fn download_url(csv: &str) -> String {
    let mut url = String::from("data:text/csv;charset=utf-8,");
    for byte in csv.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            url.push(char::from(byte));
        } else {
            write!(&mut url, "%{byte:02X}").expect("writing to String cannot fail");
        }
    }
    url
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{
        regression::RankedTest,
        requirement::Requirement,
        test_case::{TestCase, TestStatus},
    };

    fn requirement(code: &str) -> Requirement {
        Requirement {
            id: 1,
            code: code.into(),
            title: "Payment".into(),
            description: "Example".into(),
            criticality: 3,
        }
    }

    fn ranked(code: &str) -> RankedTest {
        RankedTest {
            test_case: TestCase {
                id: 1,
                code: code.into(),
                title: "Payment test".into(),
                steps: "Enter card".into(),
                expected_result: "Approved".into(),
                status: TestStatus::Fail,
            },
            max_criticality: 3,
            affected_codes: vec!["R1".into(), "R2".into()],
        }
    }

    #[test]
    fn exports_order_reasons_gaps_and_paths() {
        let plan = RegressionPlan {
            tests: vec![ranked("T02"), ranked("T01")],
            gaps: vec![requirement("R3")],
        };
        let entries = [ImpactEntry {
            requirement: requirement("R3"),
            changed: false,
            path: vec!["R1".into(), "R3".into()],
        }];
        let csv = serialize(&plan, &entries);
        let lines: Vec<_> = csv.lines().collect();
        assert_eq!(lines.len(), 5);
        assert!(lines[1].starts_with(r#""test","1","T02""#));
        assert!(lines[2].starts_with(r#""test","2","T01""#));
        assert!(lines[1].contains(
            r#""R1, R2","Maximum affected criticality: 3; latest outcome: fail; code: T02""#
        ));
        assert!(lines[3].starts_with(r#""gap","","R3""#));
        assert!(lines[4].ends_with(r#""Dependent","R1 → R3""#));
    }

    #[test]
    fn quotes_commas_quotes_newlines_and_unicode() {
        let mut csv = String::new();
        row(&mut csv, &["Café, \"payment\"\r\nnext", "plain"]);
        assert_eq!(csv, "\"Café, \"\"payment\"\"\r\nnext\",\"plain\"\r\n");
        assert!(download_url(&csv).contains("Caf%C3%A9%2C"));
        assert!(download_url(&csv).ends_with("%0D%0A"));
    }

    #[test]
    fn neutralizes_formula_like_fields() {
        for value in [
            "=1+1", "+1", "-1", "@SUM(A1)", "  =2", "\ttext", "\rtext", "\ntext", "＝1",
        ] {
            assert_eq!(spreadsheet_text(value), format!("'{value}"));
        }
        assert_eq!(spreadsheet_text("Payment - complete"), "Payment - complete");
    }

    #[test]
    fn gap_only_plan_can_be_exported() {
        let gap = requirement("R1");
        let plan = RegressionPlan {
            tests: vec![],
            gaps: vec![gap.clone()],
        };
        let csv = serialize(
            &plan,
            &[ImpactEntry {
                requirement: gap,
                changed: true,
                path: vec!["R1".into()],
            }],
        );
        assert_eq!(csv.lines().count(), 3);
        assert!(!csv.contains(r#""test","1""#));
        assert!(csv.contains(r#""gap","","R1""#));
        assert!(csv.contains(r#""Changed","R1""#));
    }
}
