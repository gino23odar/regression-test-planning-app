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
    (dir, conn, web::router(path))
}

async fn request(router: &Router, method: &str, path: &str) -> (StatusCode, String, String) {
    let response = router
        .clone()
        .oneshot(
            Request::builder()
                .method(method)
                .uri(path)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let status = response.status();
    let content_type = response
        .headers()
        .get(header::CONTENT_TYPE)
        .map(|value| value.to_str().unwrap().to_owned())
        .unwrap_or_default();
    let bytes = to_bytes(response.into_body(), 1024 * 1024).await.unwrap();
    (
        status,
        content_type,
        String::from_utf8(bytes.to_vec()).unwrap(),
    )
}

fn requirement(conn: &Connection, code: &str) -> i64 {
    requirements::create(
        conn,
        &RequirementInput::parse(code, "Requirement title", "Description", "3").unwrap(),
    )
    .unwrap()
}

#[tokio::test]
async fn atlas_page_and_assets_are_available() {
    let (_dir, _conn, router) = fixture();
    let (status, _, html) = request(&router, "GET", "/atlas").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("id=\"atlas-graph\""));
    assert!(html.contains("data-endpoint=\"/api/atlas\""));
    assert!(html.contains("href=\"/relationships\""));
    assert!(html.contains("href=\"/atlas\""));
    for (path, expected) in [
        ("/static/js/atlas.js", "text/javascript"),
        ("/static/css/atlas.css", "text/css"),
    ] {
        let (status, content_type, body) = request(&router, "GET", path).await;
        assert_eq!(status, StatusCode::OK);
        assert!(content_type.starts_with(expected));
        assert!(!body.is_empty());
    }
}

#[tokio::test]
async fn empty_graph_is_json_and_read_only() {
    let (_dir, _conn, router) = fixture();
    let (status, content_type, body) = request(&router, "GET", "/api/atlas").await;
    assert_eq!(status, StatusCode::OK);
    assert!(content_type.starts_with("application/json"));
    assert_eq!(body, r#"{"nodes":[],"edges":[]}"#);
    assert_eq!(
        request(&router, "POST", "/api/atlas").await.0,
        StatusCode::METHOD_NOT_ALLOWED
    );
}

#[tokio::test]
async fn graph_preserves_types_direction_cycles_shared_and_isolated_records() {
    let (_dir, conn, router) = fixture();
    let first = requirement(&conn, "SAME");
    let second = requirement(&conn, "R02");
    let isolated = requirement(&conn, "R03");
    let test = test_cases::create(
        &conn,
        &TestCaseInput::parse("SAME", "Test title", "Steps", "Expected", "fail").unwrap(),
    )
    .unwrap();
    assert_eq!(first, test);
    relationships::link_test(&conn, first, test).unwrap();
    relationships::link_test(&conn, second, test).unwrap();
    relationships::add_dependency(&conn, second, first).unwrap();
    relationships::add_dependency(&conn, first, second).unwrap();
    let (status, _, body) = request(&router, "GET", "/api/atlas").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body.matches("\"kind\":\"requirement\"").count(), 3);
    assert_eq!(body.matches("\"kind\":\"test\"").count(), 1);
    assert_eq!(body.matches("\"kind\":\"dependency\"").count(), 2);
    assert_eq!(body.matches("\"kind\":\"association\"").count(), 2);
    assert!(body.contains(&format!(
        r#""key":"requirement:{first}","kind":"requirement","code":"SAME""#
    )));
    assert!(body.contains(&format!(
        r#""key":"test:{test}","kind":"test","code":"SAME""#
    )));
    assert!(body.contains(&format!(r#""key":"requirement:{isolated}""#)));
    assert!(body.contains(&format!(
        r#""source":"requirement:{first}","target":"requirement:{second}","kind":"dependency""#
    )));
    assert!(body.contains(&format!(
        r#""source":"requirement:{second}","target":"requirement:{first}","kind":"dependency""#
    )));
    assert!(body.contains(&format!(
        r#""source":"requirement:{second}","target":"test:{test}","kind":"association""#
    )));
    assert_eq!(body.matches("\"covered\":true").count(), 2);
    assert_eq!(body.matches("\"covered\":false").count(), 1);
    assert!(body.contains("\"status\":\"fail\""));
    relationships::unlink_test(&conn, first, test).unwrap();
    let (_, _, updated) = request(&router, "GET", "/api/atlas").await;
    assert_eq!(updated.matches("\"kind\":\"association\"").count(), 1);
    assert_eq!(updated.matches("\"covered\":true").count(), 1);
}
