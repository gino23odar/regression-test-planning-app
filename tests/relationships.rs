use rusqlite::Connection;
use testpilot::{
    domain::{requirement::RequirementInput, test_case::TestCaseInput},
    persistence::{database, relationships as repo, requirements, test_cases},
};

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
        &TestCaseInput::parse(code, "Payment test", "Enter card", "Approved", "pass").unwrap(),
    )
    .unwrap()
}
fn fixture() -> (tempfile::TempDir, Connection) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("testpilot.db");
    database::initialize(&path).unwrap();
    let conn = database::connect(&path).unwrap();
    (dir, conn)
}

#[test]
fn links_many_to_many_and_unlinks_one_pair() {
    let (_dir, conn) = fixture();
    let a = requirement(&conn, "R1");
    let b = requirement(&conn, "R2");
    let t = test_case(&conn, "T1");
    let u = test_case(&conn, "T2");
    repo::link_test(&conn, a, t).unwrap();
    repo::link_test(&conn, b, t).unwrap();
    repo::link_test(&conn, a, u).unwrap();
    assert_eq!(repo::list_test_links(&conn).unwrap().len(), 3);
    assert!(repo::unlink_test(&conn, b, t).unwrap());
    assert!(!repo::unlink_test(&conn, b, t).unwrap());
    assert_eq!(repo::list_test_links(&conn).unwrap().len(), 2);
    assert!(requirements::get(&conn, b).unwrap().is_some());
    assert!(test_cases::get(&conn, t).unwrap().is_some());
}

#[test]
fn rejects_duplicate_and_orphan_test_links() {
    let (_dir, conn) = fixture();
    let a = requirement(&conn, "R1");
    let t = test_case(&conn, "T1");
    repo::link_test(&conn, a, t).unwrap();
    assert!(repo::link_test(&conn, a, t).is_err());
    assert!(repo::link_test(&conn, a, 999).is_err());
    assert!(repo::link_test(&conn, 999, t).is_err());
    assert_eq!(repo::list_test_links(&conn).unwrap().len(), 1);
}

#[test]
fn permits_cycles_and_preserves_direction() {
    let (_dir, conn) = fixture();
    let a = requirement(&conn, "R1");
    let b = requirement(&conn, "R2");
    repo::add_dependency(&conn, a, b).unwrap();
    repo::add_dependency(&conn, b, a).unwrap();
    let edges = repo::list_dependencies(&conn).unwrap();
    assert_eq!(edges.len(), 2);
    assert_eq!((edges[0].dependent_id, edges[0].prerequisite_id), (a, b));
    assert!(repo::remove_dependency(&conn, a, b).unwrap());
    assert!(!repo::remove_dependency(&conn, a, b).unwrap());
    let edges = repo::list_dependencies(&conn).unwrap();
    assert_eq!((edges[0].dependent_id, edges[0].prerequisite_id), (b, a));
}

#[test]
fn rejects_invalid_dependencies() {
    let (_dir, conn) = fixture();
    let a = requirement(&conn, "R1");
    let b = requirement(&conn, "R2");
    repo::add_dependency(&conn, a, b).unwrap();
    assert!(repo::add_dependency(&conn, a, b).is_err());
    assert!(repo::add_dependency(&conn, a, a).is_err());
    assert!(repo::add_dependency(&conn, a, 999).is_err());
    assert!(repo::add_dependency(&conn, 999, b).is_err());
    assert_eq!(repo::list_dependencies(&conn).unwrap().len(), 1);
}

#[test]
fn deleting_requirement_cascades_only_its_relationships() {
    let (_dir, conn) = fixture();
    let a = requirement(&conn, "R1");
    let b = requirement(&conn, "R2");
    let c = requirement(&conn, "R3");
    let t = test_case(&conn, "T1");
    repo::link_test(&conn, a, t).unwrap();
    repo::link_test(&conn, b, t).unwrap();
    repo::add_dependency(&conn, a, b).unwrap();
    repo::add_dependency(&conn, c, a).unwrap();
    repo::add_dependency(&conn, c, b).unwrap();
    assert!(requirements::delete(&conn, a).unwrap());
    let edges = repo::list_dependencies(&conn).unwrap();
    assert_eq!(edges.len(), 1);
    assert_eq!((edges[0].dependent_id, edges[0].prerequisite_id), (c, b));
    let links = repo::list_test_links(&conn).unwrap();
    assert_eq!(links.len(), 1);
    assert_eq!(links[0].requirement_id, b);
    assert!(test_cases::get(&conn, t).unwrap().is_some());
}

#[test]
fn deleting_test_cascades_only_its_links() {
    let (_dir, conn) = fixture();
    let a = requirement(&conn, "R1");
    let b = requirement(&conn, "R2");
    let t = test_case(&conn, "T1");
    let u = test_case(&conn, "T2");
    repo::link_test(&conn, a, t).unwrap();
    repo::link_test(&conn, b, t).unwrap();
    repo::link_test(&conn, b, u).unwrap();
    assert!(test_cases::delete(&conn, t).unwrap());
    let links = repo::list_test_links(&conn).unwrap();
    assert_eq!(links.len(), 1);
    assert_eq!(links[0].test_case_id, u);
    assert_eq!(requirements::list(&conn).unwrap().len(), 2);
}

#[test]
fn upgrades_version_two_and_preserves_relationships_on_restart() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("existing.db");
    let conn = database::connect(&path).unwrap();
    conn.execute_batch(include_str!("../migrations/001_requirements.sql"))
        .unwrap();
    conn.execute_batch(include_str!("../migrations/002_test_cases.sql"))
        .unwrap();
    conn.pragma_update(None, "user_version", 2).unwrap();
    let a = requirement(&conn, "R1");
    let b = requirement(&conn, "R2");
    let t = test_case(&conn, "T1");
    drop(conn);
    database::initialize(&path).unwrap();
    let conn = database::connect(&path).unwrap();
    let version: i64 = conn
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .unwrap();
    assert_eq!(version, 3);
    assert_eq!(requirements::list(&conn).unwrap().len(), 2);
    assert_eq!(test_cases::list(&conn).unwrap().len(), 1);
    repo::link_test(&conn, a, t).unwrap();
    repo::add_dependency(&conn, b, a).unwrap();
    drop(conn);
    database::initialize(&path).unwrap();
    let conn = database::connect(&path).unwrap();
    assert_eq!(repo::list_test_links(&conn).unwrap().len(), 1);
    assert_eq!(repo::list_dependencies(&conn).unwrap().len(), 1);
}
