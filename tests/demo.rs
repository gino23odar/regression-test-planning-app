use rusqlite::Connection;
use testpilot::{
    domain::{coverage::summarize, impact::analyze, regression::rank, test_case::TestCaseInput},
    persistence::{coverage, database, demo, regression, relationships, requirements, test_cases},
};

fn fixture() -> (tempfile::TempDir, Connection) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("demo.db");
    database::initialize(&path).unwrap();
    (dir, database::connect(&path).unwrap())
}

#[test]
fn demo_has_expected_counts_coverage_and_regression_order() {
    let (_dir, mut conn) = fixture();
    assert!(demo::seed(&mut conn).unwrap());
    assert_eq!(requirements::list(&conn).unwrap().len(), 6);
    assert_eq!(test_cases::list(&conn).unwrap().len(), 7);
    assert_eq!(relationships::list_test_links(&conn).unwrap().len(), 9);
    assert_eq!(relationships::list_dependencies(&conn).unwrap().len(), 4);
    let data = coverage::load(&conn).unwrap();
    let report = summarize(
        data.requirements,
        &data.test_cases,
        data.linked_requirement_ids,
    );
    assert_eq!(report.covered_requirements, 4);
    assert_eq!(format!("{:.1}", report.percentage().unwrap()), "66.7");
    assert_eq!(
        (
            report.outcomes.fail,
            report.outcomes.blocked,
            report.outcomes.not_run,
            report.outcomes.pass
        ),
        (2, 1, 1, 3)
    );
    let data = regression::load(&conn).unwrap();
    let root = data
        .graph
        .requirements
        .iter()
        .find(|r| r.code == "R01")
        .unwrap()
        .id;
    let affected = analyze(&data.graph.requirements, &data.graph.dependencies, &[root]).unwrap();
    assert_eq!(
        affected
            .iter()
            .map(|r| r.requirement.code.as_str())
            .collect::<Vec<_>>(),
        vec!["R01", "R02", "R03", "R04", "R06"]
    );
    let plan = rank(&affected, &data.tests, &data.links);
    assert_eq!(
        plan.tests
            .iter()
            .map(|row| row.test_case.code.as_str())
            .collect::<Vec<_>>(),
        vec!["T01", "T03", "T02", "T07", "T04", "T05"]
    );
    assert_eq!(
        plan.gaps
            .iter()
            .map(|gap| gap.code.as_str())
            .collect::<Vec<_>>(),
        vec!["R04", "R06"]
    );
}

#[test]
fn reseeding_and_restart_preserve_edits() {
    let (dir, mut conn) = fixture();
    assert!(demo::seed(&mut conn).unwrap());
    conn.execute(
        "UPDATE requirements SET title='Edited payment' WHERE code='R01'",
        [],
    )
    .unwrap();
    conn.execute("UPDATE test_cases SET status='pass' WHERE code='T01'", [])
        .unwrap();
    let path = dir.path().join("demo.db");
    drop(conn);
    assert!(!demo::seed_path(&path).unwrap());
    database::initialize(&path).unwrap();
    let conn = database::connect(&path).unwrap();
    assert_eq!(
        requirements::list(&conn).unwrap()[0].title,
        "Edited payment"
    );
    assert_eq!(test_cases::list(&conn).unwrap()[0].status.as_str(), "pass");
    assert_eq!(requirements::list(&conn).unwrap().len(), 6);
    assert_eq!(relationships::list_test_links(&conn).unwrap().len(), 9);
}

#[test]
fn existing_test_only_workspace_is_not_seeded() {
    let (_dir, mut conn) = fixture();
    test_cases::create(
        &conn,
        &TestCaseInput::parse("Custom", "My test", "Step", "Result", "pass").unwrap(),
    )
    .unwrap();
    assert!(!demo::seed(&mut conn).unwrap());
    assert!(requirements::list(&conn).unwrap().is_empty());
    assert_eq!(test_cases::list(&conn).unwrap().len(), 1);
    assert_eq!(test_cases::list(&conn).unwrap()[0].code, "Custom");
}

#[test]
fn seed_rolls_back_on_midway_failure() {
    let (_dir, mut conn) = fixture();
    conn.execute_batch("CREATE TRIGGER reject_demo_test BEFORE INSERT ON test_cases BEGIN SELECT RAISE(ABORT, 'forced test insertion failure'); END;").unwrap();
    assert!(demo::seed(&mut conn).is_err());
    assert!(requirements::list(&conn).unwrap().is_empty());
    assert!(test_cases::list(&conn).unwrap().is_empty());
    assert!(relationships::list_test_links(&conn).unwrap().is_empty());
    assert!(relationships::list_dependencies(&conn).unwrap().is_empty());
    conn.execute_batch("DROP TRIGGER reject_demo_test;")
        .unwrap();
    assert!(demo::seed(&mut conn).unwrap());
}
