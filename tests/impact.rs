use rusqlite::Connection;
use testpilot::{
    domain::{impact::analyze, requirement::RequirementInput},
    persistence::{database, impact, relationships, requirements},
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

#[test]
fn snapshot_preserves_propagation_direction() {
    let (_dir, conn) = fixture();
    let a = requirement(&conn, "A");
    let b = requirement(&conn, "B");
    let c = requirement(&conn, "C");
    requirement(&conn, "D");
    relationships::add_dependency(&conn, b, a).unwrap();
    relationships::add_dependency(&conn, c, b).unwrap();
    let data = impact::load(&conn).unwrap();
    let entries = analyze(&data.requirements, &data.dependencies, &[a]).unwrap();
    assert_eq!(entries.len(), 3);
    assert_eq!(entries[2].path_text(), "A → B → C");
}

#[test]
fn removing_dependency_changes_next_report() {
    let (_dir, conn) = fixture();
    let a = requirement(&conn, "A");
    let b = requirement(&conn, "B");
    relationships::add_dependency(&conn, b, a).unwrap();
    let data = impact::load(&conn).unwrap();
    assert_eq!(
        analyze(&data.requirements, &data.dependencies, &[a])
            .unwrap()
            .len(),
        2
    );
    relationships::remove_dependency(&conn, b, a).unwrap();
    let data = impact::load(&conn).unwrap();
    assert_eq!(
        analyze(&data.requirements, &data.dependencies, &[a])
            .unwrap()
            .len(),
        1
    );
    assert_eq!(requirements::list(&conn).unwrap().len(), 2);
}
