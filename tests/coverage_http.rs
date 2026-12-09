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
async fn empty_coverage_page() {
    let (_dir, _conn, router) = fixture();
    let (status, html) = request(&router, "GET", "/coverage", "").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("N/A"));
    assert!(html.contains("No requirements yet"));
}

#[tokio::test]
async fn renders_partial_coverage_and_gaps() {
    let (_dir, conn, router) = fixture();
    let t = test_case(&conn, "T1");
    for code in ["R1", "R2", "R3"] {
        let r = requirement(&conn, code);
        relationships::link_test(&conn, r, t).unwrap();
    }
    requirement(&conn, "R4-GAP");
    let (status, html) = request(&router, "GET", "/coverage", "").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("75.0%"));
    assert!(html.contains("R4-GAP"));
    assert!(html.contains("Total test cases: 1"));
    assert!(html.contains("<dt>Fail</dt><dd>1</dd>"));
}

#[tokio::test]
async fn removing_last_link_updates_both_views() {
    let (_dir, conn, router) = fixture();
    let r = requirement(&conn, "R1");
    let t = test_case(&conn, "T1");
    relationships::link_test(&conn, r, t).unwrap();
    let (status, html) = request(&router, "GET", "/coverage", "").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("100.0%"));
    let form = format!("requirement_id={r}&test_case_id={t}");
    assert_eq!(
        request(&router, "POST", "/relationships/test-links/remove", &form)
            .await
            .0,
        StatusCode::SEE_OTHER
    );
    let (status, html) = request(&router, "GET", "/coverage", "").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("0.0%"));
    let (status, html) = request(&router, "GET", "/requirements", "").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("Uncovered"));
}
