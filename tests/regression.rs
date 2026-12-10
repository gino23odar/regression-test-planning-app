use rusqlite::Connection;
use testpilot::{
    domain::{
        impact::analyze,
        regression::{RegressionPlan, rank},
        requirement::RequirementInput,
        test_case::TestCaseInput,
    },
    persistence::{database, regression, relationships, requirements, test_cases},
};

fn fixture() -> (tempfile::TempDir, Connection) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("testpilot.db");
    database::initialize(&path).unwrap();
    let conn = database::connect(&path).unwrap();
    (dir, conn)
}

fn requirement(conn: &Connection, code: &str, criticality: &str) -> i64 {
    requirements::create(
        conn,
        &RequirementInput::parse(code, "Payment", "Validate payment", criticality).unwrap(),
    )
    .unwrap()
}

fn input(code: &str, status: &str) -> TestCaseInput {
    TestCaseInput::parse(code, "Payment", "Enter card", "Approved", status).unwrap()
}

fn plan(conn: &Connection, selected: &[i64]) -> RegressionPlan {
    let data = regression::load(conn).unwrap();
    let affected = analyze(&data.graph.requirements, &data.graph.dependencies, selected).unwrap();
    rank(&affected, &data.tests, &data.links)
}

#[test]
fn snapshot_combines_transitive_impact_and_test_links() {
    let (_dir, conn) = fixture();
    let a = requirement(&conn, "A", "1");
    let b = requirement(&conn, "B", "3");
    let c = requirement(&conn, "C", "2");
    let d = requirement(&conn, "D", "3");
    relationships::add_dependency(&conn, b, a).unwrap();
    relationships::add_dependency(&conn, c, b).unwrap();
    let t = test_cases::create(&conn, &input("T1", "pass")).unwrap();
    let unrelated = test_cases::create(&conn, &input("T2", "fail")).unwrap();
    relationships::link_test(&conn, a, t).unwrap();
    relationships::link_test(&conn, b, t).unwrap();
    relationships::link_test(&conn, d, unrelated).unwrap();
    let result = plan(&conn, &[a]);
    assert_eq!(result.tests.len(), 1);
    assert_eq!(result.tests[0].affected_codes, vec!["A", "B"]);
    assert_eq!(result.tests[0].max_criticality, 3);
    assert_eq!(result.gaps.len(), 1);
    assert_eq!(result.gaps[0].id, c);
}

#[test]
fn fresh_snapshot_reflects_status_and_link_changes() {
    let (_dir, conn) = fixture();
    let a = requirement(&conn, "A", "2");
    let b = requirement(&conn, "B", "2");
    let t1 = test_cases::create(&conn, &input("T1", "pass")).unwrap();
    let t2 = test_cases::create(&conn, &input("T2", "blocked")).unwrap();
    relationships::link_test(&conn, a, t1).unwrap();
    relationships::link_test(&conn, b, t2).unwrap();
    assert_eq!(plan(&conn, &[a, b]).tests[0].test_case.id, t2);
    assert!(test_cases::update(&conn, t1, &input("T1", "fail")).unwrap());
    assert_eq!(plan(&conn, &[a, b]).tests[0].test_case.id, t1);
    assert!(relationships::unlink_test(&conn, b, t2).unwrap());
    let result = plan(&conn, &[a, b]);
    assert_eq!(result.tests.len(), 1);
    assert_eq!(result.gaps[0].id, b);
}
