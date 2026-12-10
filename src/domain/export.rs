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
