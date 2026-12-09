use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
};
use rusqlite::Connection;
use testpilot::{
    domain::requirement::RequirementInput,
    persistence::{database, relationships, requirements},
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

async fn request(router: &Router, method: &str, form: &str) -> (StatusCode, String) {
    let mut builder = Request::builder().method(method).uri("/impact");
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
    let (status, html) = request(&router, "GET", "").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("No requirements yet"));
}

#[tokio::test]
async fn renders_transitive_impact() {
    let (_dir, conn, router) = fixture();
    let a = requirement(&conn, "A");
    let b = requirement(&conn, "B");
    let c = requirement(&conn, "C");
    requirement(&conn, "ISOLATED");
    relationships::add_dependency(&conn, b, a).unwrap();
    relationships::add_dependency(&conn, c, b).unwrap();
    let (status, html) = request(&router, "POST", &format!("changed_{a}=1")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("Affected requirements: 3"));
    assert!(html.contains("A → B → C"));
    assert!(!html.contains("<td>ISOLATED</td>"));
}

#[tokio::test]
async fn rejects_empty_malformed_and_stale_selection() {
    let (_dir, conn, router) = fixture();
    requirement(&conn, "A");
    for (form, expected) in [
        ("", "Select at least one"),
        ("changed_invalid=1", "Invalid requirement selection"),
        ("changed_99999=1", "no longer exists"),
    ] {
        let (status, html) = request(&router, "POST", form).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert!(html.contains(expected));
    }
    assert_eq!(requirements::list(&conn).unwrap().len(), 1);
}

#[tokio::test]
async fn multiple_roots_and_cycles_preserve_selection() {
    let (_dir, conn, router) = fixture();
    let a = requirement(&conn, "A");
    let b = requirement(&conn, "B");
    let c = requirement(&conn, "C");
    relationships::add_dependency(&conn, b, a).unwrap();
    relationships::add_dependency(&conn, a, b).unwrap();
    relationships::add_dependency(&conn, c, b).unwrap();
    let (status, html) = request(&router, "POST", &format!("changed_{b}=1&changed_{a}=1")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("Affected requirements: 3"));
    assert!(html.contains("B → C"));
    assert!(html.contains(&format!(r#"name="changed_{a}" value="1" checked"#)));
    assert!(html.contains(&format!(r#"name="changed_{b}" value="1" checked"#)));
    assert_eq!(html.matches("<td>Changed</td>").count(), 2);
}
