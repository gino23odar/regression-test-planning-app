use std::path::Path;

use rusqlite::Connection;
use testpilot::{
    domain::requirement::RequirementInput,
    persistence::{database, requirements as repo},
};

fn input(code: &str, title: &str) -> RequirementInput {
    RequirementInput::parse(code, title, "Validate the payment workflow", "3").unwrap()
}

fn fixture() -> (tempfile::TempDir, Connection) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("testpilot.db");
    database::initialize(&path).unwrap();
    let connection = database::connect(&path).unwrap();
    (dir, connection)
}

#[test]
fn creates_edits_and_reopens() {
    let (dir, connection) = fixture();
    let id = repo::create(&connection, &input("R1", "Authorise payment")).unwrap();
    let edited = RequirementInput::parse(
        "R01",
        "Confirm payment",
        "Confirm approved transaction",
        "2",
    )
    .unwrap();
    assert!(repo::update(&connection, id, &edited).unwrap());
    drop(connection);
    let connection = database::connect(&dir.path().join("testpilot.db")).unwrap();
    let saved = repo::get(&connection, id).unwrap().unwrap();
    assert_eq!(saved.id, id);
    assert_eq!(saved.code, "R01");
    assert_eq!(saved.title, "Confirm payment");
    assert_eq!(saved.description, "Confirm approved transaction");
    assert_eq!(saved.criticality, 2);
}

#[test]
fn duplicate_codes_do_not_change_existing_records() {
    let (_dir, connection) = fixture();
    let first = repo::create(&connection, &input("R1", "Authorise payment")).unwrap();
    let second = repo::create(&connection, &input("R2", "Confirm checkout")).unwrap();
    assert!(repo::create(&connection, &input("R1", "Duplicate")).is_err());
    assert!(repo::update(&connection, second, &input("R1", "Duplicate edit")).is_err());
    assert_eq!(repo::list(&connection).unwrap().len(), 2);
    assert_eq!(
        repo::get(&connection, first).unwrap().unwrap().title,
        "Authorise payment"
    );
    assert_eq!(repo::get(&connection, second).unwrap().unwrap().code, "R2");
}

#[test]
fn deletes_only_the_requested_record() {
    let (_dir, connection) = fixture();
    let first = repo::create(&connection, &input("R1", "Authorise payment")).unwrap();
    let second = repo::create(&connection, &input("R2", "Confirm checkout")).unwrap();
    assert!(repo::delete(&connection, first).unwrap());
    assert!(repo::get(&connection, first).unwrap().is_none());
    assert!(!repo::delete(&connection, first).unwrap());
    assert!(!repo::update(&connection, first, &input("R1", "Missing")).unwrap());
    assert!(repo::get(&connection, second).unwrap().is_some());
    let third = repo::create(&connection, &input("R3", "Refund eligibility")).unwrap();
    assert_ne!(third, first);
}

fn version(path: &Path) -> i64 {
    database::connect(path)
        .unwrap()
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap()
}

#[test]
fn migration_preserves_records_on_restart() {
    let (dir, connection) = fixture();
    repo::create(&connection, &input("R1", "Authorise payment")).unwrap();
    drop(connection);
    let path = dir.path().join("testpilot.db");
    database::initialize(&path).unwrap();
    assert_eq!(version(&path), 3);
    assert_eq!(
        repo::list(&database::connect(&path).unwrap())
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn upgrades_foundation_database() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("foundation.db");
    drop(Connection::open(&path).unwrap());
    assert_eq!(version(&path), 0);
    database::initialize(&path).unwrap();
    assert_eq!(version(&path), 3);
    assert!(
        repo::list(&database::connect(&path).unwrap())
            .unwrap()
            .is_empty()
    );
}

#[test]
fn database_rejects_invalid_criticality() {
    let (_dir, connection) = fixture();
    let result = connection.execute("INSERT INTO requirements (code, title, description, criticality) VALUES ('R1', 'Payment', 'Description', 4)", []);
    assert!(result.is_err());
    assert!(repo::list(&connection).unwrap().is_empty());
}
