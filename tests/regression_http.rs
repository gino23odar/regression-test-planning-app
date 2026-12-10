use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
};
use rusqlite::Connection;
use testpilot::{
    domain::{requirement::RequirementInput, test_case::TestCaseInput},
    persistence::{database, relationships, requirements, test_cases},
    web,
};
use tower::ServiceExt;

fn fixture() -> (tempfile::TempDir, Connection, Router) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("testpilot.db");
    database::initialize(&path).unwrap();
    let conn = database::connect(&path).unwrap();
    let router = web::router(path);
    (dir, conn, router)
}

fn requirement(conn: &Connection, code: &str, criticality: &str) -> i64 {
    requirements::create(
        conn,
        &RequirementInput::parse(code, "Payment", "Validate payment", criticality).unwrap(),
    )
    .unwrap()
}

fn test(conn: &Connection, code: &str, status: &str) -> i64 {
    test_cases::create(
        conn,
        &TestCaseInput::parse(code, "Payment test", "Enter card", "Approved", status).unwrap(),
    )
    .unwrap()
}

async fn request(router: &Router, method: &str, path: &str, form: &str) -> (StatusCode, String) {
    let mut builder = Request::builder().method(method).uri(path);
    if method == "POST" {
        builder = builder.header(header::CONTENT_TYPE, "application/x-www-form-urlencoded");
    }
    let response = router
        .clone()
        .oneshot(builder.body(Body::from(form.to_owned())).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 64 * 1024).await.unwrap();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

#[tokio::test]
async fn empty_workspace_has_guidance() {
    let (_dir, _conn, router) = fixture();
    let (status, html) = request(&router, "GET", "/regression", "").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("No requirements yet"));
}

#[tokio::test]
async fn renders_ranked_tests_paths_and_gaps() {
    let (_dir, conn, router) = fixture();
    let a = requirement(&conn, "A", "2");
    let b = requirement(&conn, "B", "3");
    let c = requirement(&conn, "C", "1");
    let d = requirement(&conn, "D", "3");
    relationships::add_dependency(&conn, b, a).unwrap();
    relationships::add_dependency(&conn, c, b).unwrap();
    let t1 = test(&conn, "T01", "fail");
    let t2 = test(&conn, "T02", "pass");
    let t3 = test(&conn, "T03", "fail");
    relationships::link_test(&conn, a, t1).unwrap();
    relationships::link_test(&conn, a, t2).unwrap();
    relationships::link_test(&conn, b, t2).unwrap();
    relationships::link_test(&conn, d, t3).unwrap();
    let (status, html) = request(&router, "POST", "/regression", &format!("changed_{a}=1")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("Ranked tests: 2"));
    assert!(html.contains("Coverage gaps: 1"));
    assert!(html.contains("Affected requirements: 3"));
    assert!(html.contains("A → B → C"));
    assert!(html.contains("A, B"));
    assert!(html.contains("Maximum affected criticality: 3; latest outcome: pass"));
    assert!(html.find(">T02</a>").unwrap() < html.find(">T01</a>").unwrap());
    assert!(!html.contains(">T03</a>"));
    assert_eq!(html.matches(">T02</a>").count(), 1);
    assert!(html.contains("<td>C</td>"));
}

#[tokio::test]
async fn rejects_empty_malformed_and_stale_selection() {
    let (_dir, conn, router) = fixture();
    requirement(&conn, "A", "2");
    for (form, expected) in [
        ("", "Select at least one"),
        ("changed_invalid=1", "Invalid requirement selection"),
        ("changed_99999=1", "no longer exists"),
    ] {
        let (status, html) = request(&router, "POST", "/regression", form).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert!(html.contains(expected));
    }
    assert_eq!(requirements::list(&conn).unwrap().len(), 1);
}

#[tokio::test]
async fn impact_handoff_preserves_multiple_roots_and_cycles() {
    let (_dir, conn, router) = fixture();
    let a = requirement(&conn, "A", "2");
    let b = requirement(&conn, "B", "3");
    relationships::add_dependency(&conn, b, a).unwrap();
    relationships::add_dependency(&conn, a, b).unwrap();
    let t = test(&conn, "T01", "fail");
    relationships::link_test(&conn, a, t).unwrap();
    relationships::link_test(&conn, b, t).unwrap();
    let form = format!("changed_{a}=1&changed_{b}=1");
    let (status, html) = request(&router, "POST", "/impact", &form).await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains(r#"action="/regression""#));
    for id in [a, b] {
        assert!(html.contains(&format!(r#"type="hidden" name="changed_{id}" value="1""#)));
    }
    let (status, html) = request(&router, "POST", "/regression", &form).await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("Ranked tests: 1"));
    assert!(html.contains("Coverage gaps: 0"));
    assert!(html.contains("Affected requirements: 2"));
    for id in [a, b] {
        assert!(html.contains(&format!(r#"name="changed_{id}" value="1" checked"#)));
    }
}
