use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
};
use testpilot::{persistence::database, web};
use tower::ServiceExt;

async fn get(path: &str) -> axum::response::Response {
    let dir = tempfile::tempdir().unwrap();
    let path_db = dir.path().join("testpilot.db");
    database::initialize(&path_db).unwrap();
    web::router(path_db)
        .oneshot(Request::builder().uri(path).body(Body::empty()).unwrap())
        .await
        .unwrap()
}

#[tokio::test]
async fn home_renders_html() {
    let response = get("/").await;
    assert_eq!(response.status(), StatusCode::OK);
    assert!(
        response.headers()[header::CONTENT_TYPE]
            .to_str()
            .unwrap()
            .starts_with("text/html")
    );
    let body = to_bytes(response.into_body(), 64 * 1024).await.unwrap();
    let html = std::str::from_utf8(&body).unwrap();
    assert!(html.contains("TestPilot"));
    assert!(html.contains("Workspace overview"));
    assert!(html.contains(r#"id="dashboard-coverage">N/A</p>"#));
    assert!(html.contains(r#"id="dashboard-requirements">0</p>"#));
    assert!(html.contains("Skip to main content"));
    assert!(html.contains("aria-label=\"Main navigation\""));
    assert!(html.contains("/static/js/shell.js"));
    for path in [
        "/requirements",
        "/test-cases",
        "/relationships",
        "/coverage",
        "/impact",
        "/regression",
    ] {
        assert!(html.contains(&format!("href=\"{path}\"")));
    }
}

#[tokio::test]
async fn health_reports_liveness() {
    let response = get("/health").await;
    assert_eq!(response.status(), StatusCode::OK);
    let body = to_bytes(response.into_body(), 64).await.unwrap();
    assert_eq!(&body[..], b"ok");
}

#[tokio::test]
async fn stylesheet_is_served_as_css() {
    let response = get("/static/css/styles.css").await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers()[header::CONTENT_TYPE],
        "text/css; charset=utf-8"
    );
}

#[tokio::test]
async fn shell_script_is_served_as_javascript() {
    let response = get("/static/js/shell.js").await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers()[header::CONTENT_TYPE],
        "text/javascript; charset=utf-8"
    );
    let body = to_bytes(response.into_body(), 64 * 1024).await.unwrap();
    let script = std::str::from_utf8(&body).unwrap();
    assert!(script.contains("sidebar-toggle"));
}

#[tokio::test]
async fn unknown_route_returns_404() {
    assert_eq!(get("/missing").await.status(), StatusCode::NOT_FOUND);
}

#[test]
fn database_initialization_is_repeatable_and_enables_foreign_keys() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("nested/testpilot.db");
    database::initialize(&path).unwrap();
    database::initialize(&path).unwrap();
    assert!(path.is_file());
    let connection = database::connect(&path).unwrap();
    let enabled: i64 = connection
        .query_row("PRAGMA foreign_keys", [], |row| row.get(0))
        .unwrap();
    assert_eq!(enabled, 1);
}

#[test]
fn database_initialization_rejects_directory_as_file() {
    let dir = tempfile::tempdir().unwrap();
    assert!(database::initialize(dir.path()).is_err());
}
