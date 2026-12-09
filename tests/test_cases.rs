use rusqlite::Connection;
use testpilot::{
    domain::test_case::{TestCaseInput, TestStatus},
    persistence::{database, requirements, test_cases as repo},
};

fn input(code: &str, status: &str) -> TestCaseInput {
    TestCaseInput::parse(
        code,
        "Authorise payment",
        "Enter valid card",
        "Payment approved",
        status,
    )
    .unwrap()
}

fn fixture() -> (tempfile::TempDir, Connection) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("testpilot.db");
    database::initialize(&path).unwrap();
    let connection = database::connect(&path).unwrap();
    (dir, connection)
}

fn version(connection: &Connection) -> i64 {
    connection
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap()
}

#[test]
fn creates_edits_and_reopens() {
    let (dir, connection) = fixture();
    let id = repo::create(&connection, &input("T1", "not run")).unwrap();
    assert_eq!(
        repo::get(&connection, id).unwrap().unwrap().status,
        TestStatus::NotRun
    );
    for status in ["pass", "blocked", "fail"] {
        let edited = TestCaseInput::parse(
            "T01",
            "Declined payment",
            "Enter declined card",
            "Payment rejected",
            status,
        )
        .unwrap();
        assert!(repo::update(&connection, id, &edited).unwrap());
        assert_eq!(
            repo::get(&connection, id).unwrap().unwrap().status.as_str(),
            status
        );
    }
    drop(connection);
    let connection = database::connect(&dir.path().join("testpilot.db")).unwrap();
    let saved = repo::get(&connection, id).unwrap().unwrap();
    assert_eq!(saved.id, id);
    assert_eq!(saved.code, "T01");
    assert_eq!(saved.title, "Declined payment");
    assert_eq!(saved.steps, "Enter declined card");
    assert_eq!(saved.expected_result, "Payment rejected");
    assert_eq!(saved.status, TestStatus::Fail);
}

#[test]
fn duplicate_codes_do_not_change_existing_cases() {
    let (_dir, connection) = fixture();
    let first = repo::create(&connection, &input("T1", "pass")).unwrap();
    let second = repo::create(&connection, &input("T2", "blocked")).unwrap();
    assert!(repo::create(&connection, &input("T1", "fail")).is_err());
    assert!(repo::update(&connection, second, &input("T1", "fail")).is_err());
    let cases = repo::list(&connection).unwrap();
    assert_eq!(cases.len(), 2);
    assert_eq!(cases[0].id, first);
    assert_eq!(cases[0].status, TestStatus::Pass);
    assert_eq!(cases[1].id, second);
    assert_eq!(cases[1].code, "T2");
    assert_eq!(cases[1].status, TestStatus::Blocked);
}

#[test]
fn deletes_only_the_requested_case() {
    let (_dir, connection) = fixture();
    let first = repo::create(&connection, &input("T1", "pass")).unwrap();
    let second = repo::create(&connection, &input("T2", "fail")).unwrap();
    assert!(repo::delete(&connection, first).unwrap());
    assert!(repo::get(&connection, first).unwrap().is_none());
    assert!(!repo::delete(&connection, first).unwrap());
    assert!(!repo::update(&connection, first, &input("T1", "pass")).unwrap());
    assert!(repo::get(&connection, second).unwrap().is_some());
}

#[test]
fn upgrades_version_one_without_losing_requirements() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("existing.db");
    let connection = database::connect(&path).unwrap();
    connection
        .execute_batch(include_str!("../migrations/001_requirements.sql"))
        .unwrap();
    connection.pragma_update(None, "user_version", 1).unwrap();
    connection.execute("INSERT INTO requirements (code,title,description,criticality) VALUES ('R1','Payment','Validate card',3)", []).unwrap();
    drop(connection);
    database::initialize(&path).unwrap();
    let connection = database::connect(&path).unwrap();
    assert_eq!(version(&connection), 3);
    assert_eq!(requirements::list(&connection).unwrap()[0].code, "R1");
    assert!(repo::list(&connection).unwrap().is_empty());
    repo::create(&connection, &input("T1", "not run")).unwrap();
}

#[test]
fn migration_preserves_cases_on_restart() {
    let (dir, connection) = fixture();
    repo::create(&connection, &input("T1", "fail")).unwrap();
    drop(connection);
    let path = dir.path().join("testpilot.db");
    database::initialize(&path).unwrap();
    let connection = database::connect(&path).unwrap();
    assert_eq!(version(&connection), 3);
    assert_eq!(repo::list(&connection).unwrap()[0].status, TestStatus::Fail);
}

#[test]
fn database_rejects_invalid_status() {
    let (_dir, connection) = fixture();
    let result = connection.execute("INSERT INTO test_cases (code,title,steps,expected_result,status) VALUES ('T1','Payment','Enter card','Approved','unknown')", []);
    assert!(result.is_err());
    assert!(repo::list(&connection).unwrap().is_empty());
}
