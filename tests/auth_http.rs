use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
    response::Response,
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use testpilot::{
    persistence::{database, requirements},
    web::{self, auth::AccessConfig},
};
use tower::ServiceExt;

const USERNAME: &str = "demo";
const PASSWORD: &str = "test-only-password-not-secret";
const ORIGIN: &str = "https://testpilot.example";

fn fixture() -> (tempfile::TempDir, Router) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("testpilot.db");

    database::initialize(&path).unwrap();

    let access = AccessConfig::new(USERNAME, PASSWORD, ORIGIN).unwrap();

    let app = web::router_with_access(path, Some(access));

    (dir, app)
}

fn credentials(password: &str) -> String {
    format!(
        "Basic {}",
        STANDARD.encode(format!("{USERNAME}:{password}"))
    )
}

async fn request(
    app: &Router,
    method: Method,
    path: &str,
    authorization: Option<&str>,
    origin: Option<&str>,
    body: &str,
) -> Response {
    let mut builder = Request::builder().method(method).uri(path);

    if let Some(value) = authorization {
        builder = builder.header(header::AUTHORIZATION, value);
    }

    if let Some(value) = origin {
        builder = builder.header(header::ORIGIN, value);
    }

    if !body.is_empty() {
        builder = builder.header(header::CONTENT_TYPE, "application/x-www-form-urlencoded");
    }

    app.clone()
        .oneshot(builder.body(Body::from(body.to_owned())).unwrap())
        .await
        .unwrap()
}

#[tokio::test]
async fn protected_pages_reject_unauthenticated_requests() {
    let (_dir, app) = fixture();

    for path in [
        "/",
        "/requirements",
        "/requirements/new",
        "/requirements/1/edit",
        "/requirements/1/delete",
        "/test-cases",
        "/test-cases/new",
        "/test-cases/1/edit",
        "/test-cases/1/delete",
        "/relationships",
        "/coverage",
        "/impact",
        "/regression",
        "/atlas",
        "/api/atlas",
        "/api/atlas/impact/1",
        "/static/css/styles.css",
        "/static/js/atlas.js",
    ] {
        let response = request(&app, Method::GET, path, None, None, "").await;

        assert_eq!(response.status(), StatusCode::UNAUTHORIZED, "{path}");

        assert!(response.headers().contains_key(header::WWW_AUTHENTICATE));
    }
}

#[tokio::test]
async fn health_remains_public() {
    let (_dir, app) = fixture();

    for method in [Method::GET, Method::HEAD] {
        let response = request(&app, method, "/health", None, None, "").await;

        assert_eq!(response.status(), StatusCode::OK);
    }
}

#[tokio::test]
async fn incorrect_credentials_are_rejected() {
    let (_dir, app) = fixture();

    let incorrect = credentials("incorrect-password");

    let response = request(&app, Method::GET, "/", Some(&incorrect), None, "").await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn correct_credentials_allow_workspace_access() {
    let (_dir, app) = fixture();

    let authorization = credentials(PASSWORD);

    for path in [
        "/",
        "/requirements",
        "/test-cases",
        "/relationships",
        "/coverage",
        "/impact",
        "/regression",
        "/atlas",
        "/api/atlas",
        "/static/css/styles.css",
    ] {
        let response = request(&app, Method::GET, path, Some(&authorization), None, "").await;

        assert_eq!(response.status(), StatusCode::OK, "{path}");

        assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
    }
}

#[tokio::test]
async fn unauthenticated_modifications_are_rejected() {
    let (dir, app) = fixture();

    let response = request(
        &app,
        Method::POST,
        "/requirements",
        None,
        Some(ORIGIN),
        "code=R99&title=Test&description=Security&criticality=3",
    )
    .await;

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

    let conn = database::connect(&dir.path().join("testpilot.db")).unwrap();

    assert!(requirements::list(&conn).unwrap().is_empty());
}

#[tokio::test]
async fn invalid_origins_cannot_modify_workspace() {
    let (dir, app) = fixture();

    let authorization = credentials(PASSWORD);

    for origin in [
        None,
        Some("null"),
        Some("https://another.example"),
        Some("https://testpilot.example.attacker.example"),
        Some("http://testpilot.example"),
    ] {
        let response = request(
            &app,
            Method::POST,
            "/requirements",
            Some(&authorization),
            origin,
            "code=R99&title=Test&description=Security&criticality=3",
        )
        .await;

        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }

    let conn = database::connect(&dir.path().join("testpilot.db")).unwrap();

    assert!(requirements::list(&conn).unwrap().is_empty());
}

#[tokio::test]
async fn all_post_routes_require_the_configured_origin() {
    let (_dir, app) = fixture();

    let authorization = credentials(PASSWORD);

    for path in [
        "/requirements",
        "/requirements/1/edit",
        "/requirements/1/delete",
        "/test-cases",
        "/test-cases/1/edit",
        "/test-cases/1/delete",
        "/relationships/test-links",
        "/relationships/test-links/remove",
        "/relationships/dependencies",
        "/relationships/dependencies/remove",
        "/impact",
        "/regression",
    ] {
        let response = request(
            &app,
            Method::POST,
            path,
            Some(&authorization),
            Some("https://untrusted.example"),
            "",
        )
        .await;

        assert_eq!(response.status(), StatusCode::FORBIDDEN, "{path}");
    }
}

#[tokio::test]
async fn correct_origin_allows_authenticated_modification() {
    let (dir, app) = fixture();

    let authorization = credentials(PASSWORD);

    let response = request(
        &app,
        Method::POST,
        "/requirements",
        Some(&authorization),
        Some(ORIGIN),
        "code=R99&title=Test&description=Security&criticality=3",
    )
    .await;

    assert_eq!(response.status(), StatusCode::SEE_OTHER);

    let conn = database::connect(&dir.path().join("testpilot.db")).unwrap();

    let records = requirements::list(&conn).unwrap();

    assert_eq!(records.len(), 1);
    assert_eq!(records[0].code, "R99");
}

#[tokio::test]
async fn local_router_remains_accessible_without_credentials() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("testpilot.db");

    database::initialize(&path).unwrap();

    let app = web::router(path);

    let response = request(&app, Method::GET, "/", None, None, "").await;

    assert_eq!(response.status(), StatusCode::OK);
}
