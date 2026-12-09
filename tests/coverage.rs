use rusqlite::Connection;
use testpilot::{
    domain::{
        coverage::{CoverageReport, summarize},
        requirement::RequirementInput,
        test_case::TestCaseInput,
    },
    persistence::{coverage, database, relationships, requirements, test_cases},
};

fn fixture() -> (tempfile::TempDir, Connection) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("testpilot.db");
    database::initialize(&path).unwrap();
    let conn = database::connect(&path).unwrap();
    (dir, conn)
}
fn requirement(conn: &Connection, code: &str) -> i64 {
    requirements::create(
        conn,
        &RequirementInput::parse(code, "Payment", "Validate card", "3").unwrap(),
    )
    .unwrap()
}
fn test_case(conn: &Connection, code: &str) -> i64 {
    test_cases::create(
        conn,
        &TestCaseInput::parse(code, "Payment test", "Enter card", "Approved", "fail").unwrap(),
    )
    .unwrap()
}
fn report(conn: &Connection) -> CoverageReport {
    let data = coverage::load(conn).unwrap();
    summarize(
        data.requirements,
        &data.test_cases,
        data.linked_requirement_ids,
    )
}

#[test]
fn loads_distinct_coverage_and_outcomes() {
    let (_dir, conn) = fixture();
    let a = requirement(&conn, "R1");
    let b = requirement(&conn, "R2");
    let gap = requirement(&conn, "R3");
    let t = test_case(&conn, "T1");
    let u = test_case(&conn, "T2");
    relationships::link_test(&conn, a, t).unwrap();
    relationships::link_test(&conn, b, t).unwrap();
    relationships::link_test(&conn, a, u).unwrap();
    let result = report(&conn);
    assert_eq!(result.covered_requirements, 2);
    assert_eq!(result.uncovered[0].id, gap);
    assert_eq!(result.total_tests, 2);
    assert_eq!(result.outcomes.fail, 2);
}

#[test]
fn unlink_and_delete_recalculate_coverage() {
    let (_dir, conn) = fixture();
    let r = requirement(&conn, "R1");
    let t = test_case(&conn, "T1");
    let u = test_case(&conn, "T2");
    relationships::link_test(&conn, r, t).unwrap();
    relationships::link_test(&conn, r, u).unwrap();
    relationships::unlink_test(&conn, r, t).unwrap();
    assert_eq!(report(&conn).percentage(), Some(100.0));
    test_cases::delete(&conn, u).unwrap();
    assert_eq!(report(&conn).percentage(), Some(0.0));
    assert_eq!(report(&conn).uncovered[0].id, r);
}

#[test]
fn deletion_changes_denominator() {
    let (_dir, conn) = fixture();
    let a = requirement(&conn, "R1");
    let b = requirement(&conn, "R2");
    let t = test_case(&conn, "T1");
    relationships::link_test(&conn, a, t).unwrap();
    assert_eq!(report(&conn).percentage(), Some(50.0));
    requirements::delete(&conn, b).unwrap();
    assert_eq!(report(&conn).percentage(), Some(100.0));
    requirements::delete(&conn, a).unwrap();
    assert_eq!(report(&conn).percentage(), None);
}
