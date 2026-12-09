use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
};
use rusqlite::Connection;
use testpilot::{
    domain::{requirement::RequirementInput, test_case::TestCaseInput},
    persistence::{database, relationships as repo, requirements, test_cases},
    web,
};
use tower::ServiceExt;

struct Fixture {
    _dir: tempfile::TempDir,
    conn: Connection,
    router: Router,
    a: i64,
    b: i64,
    t: i64,
}
fn fixture() -> Fixture {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("testpilot.db");
    database::initialize(&path).unwrap();
    let conn = database::connect(&path).unwrap();
    let a = requirements::create(
        &conn,
        &RequirementInput::parse("R01", "Payment", "Card", "3").unwrap(),
    )
    .unwrap();
    let b = requirements::create(
        &conn,
        &RequirementInput::parse("R02", "Checkout", "Confirmation", "2").unwrap(),
    )
    .unwrap();
    let t = test_cases::create(
        &conn,
        &TestCaseInput::parse("T01", "Test payment", "Enter card", "Approved", "pass").unwrap(),
    )
    .unwrap();
    Fixture {
        _dir: dir,
        conn,
        router: web::router(path),
        a,
        b,
        t,
    }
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
fn link(a: i64, t: i64) -> String {
    format!("requirement_id={a}&test_case_id={t}")
}
fn edge(a: i64, b: i64) -> String {
    format!("dependent_id={a}&prerequisite_id={b}")
}

#[tokio::test]
async fn links_appear_in_both_management_views_and_can_be_removed() {
    let f = fixture();
    for id in [f.a, f.b] {
        assert_eq!(
            request(
                &f.router,
                "POST",
                "/relationships/test-links",
                &link(id, f.t)
            )
            .await
            .0,
            StatusCode::SEE_OTHER
        );
    }
    let (_, requirements_html) = request(&f.router, "GET", "/requirements", "").await;
    assert!(requirements_html.contains("<td>T01</td>"));
    let (_, cases_html) = request(&f.router, "GET", "/test-cases", "").await;
    assert!(cases_html.contains("<td>R01, R02</td>"));
    assert_eq!(
        request(
            &f.router,
            "POST",
            "/relationships/test-links/remove",
            &link(f.a, f.t)
        )
        .await
        .0,
        StatusCode::SEE_OTHER
    );
    let links = repo::list_test_links(&f.conn).unwrap();
    assert_eq!(links.len(), 1);
    assert_eq!(links[0].requirement_id, f.b);
}

#[tokio::test]
async fn displays_and_removes_directed_dependencies() {
    let f = fixture();
    let data = edge(f.b, f.a);
    assert_eq!(
        request(&f.router, "POST", "/relationships/dependencies", &data)
            .await
            .0,
        StatusCode::SEE_OTHER
    );
    let (status, html) = request(&f.router, "GET", "/relationships", "").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("<td>R02</td><td>R01</td>"));
    let (_, html) = request(&f.router, "GET", "/requirements", "").await;
    assert!(html.contains("Linked tests"));
    assert!(html.contains("<td>R01</td>"));
    assert_eq!(
        request(
            &f.router,
            "POST",
            "/relationships/dependencies/remove",
            &data
        )
        .await
        .0,
        StatusCode::SEE_OTHER
    );
    assert!(repo::list_dependencies(&f.conn).unwrap().is_empty());
}

#[tokio::test]
async fn rejects_duplicate_self_and_missing_relationships() {
    let f = fixture();
    let data = link(f.a, f.t);
    assert_eq!(
        request(&f.router, "POST", "/relationships/test-links", &data)
            .await
            .0,
        StatusCode::SEE_OTHER
    );
    let (status, html) = request(&f.router, "POST", "/relationships/test-links", &data).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(html.contains("already exists"));
    let (status, html) = request(
        &f.router,
        "POST",
        "/relationships/dependencies",
        &edge(f.a, f.a),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(html.contains("cannot depend on itself"));
    assert_eq!(
        request(
            &f.router,
            "POST",
            "/relationships/test-links",
            &link(f.a, 999)
        )
        .await
        .0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        request(
            &f.router,
            "POST",
            "/relationships/dependencies/remove",
            &edge(f.a, f.b)
        )
        .await
        .0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(repo::list_test_links(&f.conn).unwrap().len(), 1);
    assert!(repo::list_dependencies(&f.conn).unwrap().is_empty());
}

#[tokio::test]
async fn deletion_routes_cascade_after_confirmation() {
    let f = fixture();
    repo::link_test(&f.conn, f.a, f.t).unwrap();
    repo::link_test(&f.conn, f.b, f.t).unwrap();
    repo::add_dependency(&f.conn, f.b, f.a).unwrap();
    let path = format!("/requirements/{}/delete", f.a);
    let (status, html) = request(&f.router, "GET", &path, "").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("dependencies will also be removed"));
    assert_eq!(repo::list_test_links(&f.conn).unwrap().len(), 2);
    assert_eq!(
        request(&f.router, "POST", &path, "").await.0,
        StatusCode::SEE_OTHER
    );
    assert_eq!(repo::list_test_links(&f.conn).unwrap().len(), 1);
    assert!(repo::list_dependencies(&f.conn).unwrap().is_empty());
    let path = format!("/test-cases/{}/delete", f.t);
    assert_eq!(request(&f.router, "GET", &path, "").await.0, StatusCode::OK);
    assert_eq!(repo::list_test_links(&f.conn).unwrap().len(), 1);
    assert_eq!(
        request(&f.router, "POST", &path, "").await.0,
        StatusCode::SEE_OTHER
    );
    assert!(repo::list_test_links(&f.conn).unwrap().is_empty());
    assert!(requirements::get(&f.conn, f.b).unwrap().is_some());
}
