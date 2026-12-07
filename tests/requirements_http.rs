use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
};
use testpilot::{
    persistence::{database, requirements as repo},
    web,
};
use tower::ServiceExt;

fn fixture() -> (tempfile::TempDir, Router) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("testpilot.db");
    database::initialize(&path).unwrap();
    let router = web::router(path);
    (dir, router)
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

const VALID: &str = "code=R1&title=Authorise+payment&description=Validate+card&criticality=3";

#[tokio::test]
async fn lists_creates_and_edits_requirements() {
    let (dir, router) = fixture();
    let (status, html) = request(&router, "GET", "/requirements", "").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("No requirements yet"));
    let (status, html) = request(&router, "GET", "/requirements/new", "").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("for=\"criticality\""));
    assert_eq!(
        request(&router, "POST", "/requirements", VALID).await.0,
        StatusCode::SEE_OTHER
    );
    let connection = database::connect(&dir.path().join("testpilot.db")).unwrap();
    let id = repo::list(&connection).unwrap()[0].id;
    let edit_path = format!("/requirements/{id}/edit");
    let (status, html) = request(&router, "GET", &edit_path, "").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("Authorise payment"));
    assert_eq!(
        request(
            &router,
            "POST",
            &edit_path,
            "code=R1&title=Confirm+payment&description=Confirm+card&criticality=2"
        )
        .await
        .0,
        StatusCode::SEE_OTHER
    );
    let (status, html) = request(&router, "GET", "/requirements", "").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("Confirm payment"));
    assert_eq!(repo::get(&connection, id).unwrap().unwrap().criticality, 2);
}

#[tokio::test]
async fn rejects_duplicate_and_invalid_forms() {
    let (dir, router) = fixture();
    assert_eq!(
        request(&router, "POST", "/requirements", VALID).await.0,
        StatusCode::SEE_OTHER
    );
    let (status, html) = request(&router, "POST", "/requirements", VALID).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(html.contains("already exists"));
    let (status, html) = request(
        &router,
        "POST",
        "/requirements",
        "code=R2&title=Invalid&description=Example&criticality=4",
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(html.contains("between 1 and 3"));
    assert_eq!(
        request(&router, "POST", "/requirements", "code=R2&criticality=2")
            .await
            .0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let connection = database::connect(&dir.path().join("testpilot.db")).unwrap();
    assert_eq!(repo::list(&connection).unwrap().len(), 1);
}

#[tokio::test]
async fn confirms_before_deleting_and_handles_missing_records() {
    let (dir, router) = fixture();
    assert_eq!(
        request(&router, "POST", "/requirements", VALID).await.0,
        StatusCode::SEE_OTHER
    );
    let connection = database::connect(&dir.path().join("testpilot.db")).unwrap();
    let id = repo::list(&connection).unwrap()[0].id;
    let path = format!("/requirements/{id}/delete");
    let (status, html) = request(&router, "GET", &path, "").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("Confirm deletion"));
    assert!(repo::get(&connection, id).unwrap().is_some());
    assert_eq!(
        request(&router, "POST", &path, "").await.0,
        StatusCode::SEE_OTHER
    );
    assert!(repo::get(&connection, id).unwrap().is_none());
    assert_eq!(
        request(&router, "GET", &path, "").await.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        request(&router, "GET", &format!("/requirements/{id}/edit"), "")
            .await
            .0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        request(&router, "POST", &format!("/requirements/{id}/edit"), VALID)
            .await
            .0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        request(&router, "POST", &path, "").await.0,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn escapes_user_supplied_html() {
    let (_dir, router) = fixture();
    let data =
        "code=R1&title=%3Cscript%3Ealert%281%29%3C%2Fscript%3E&description=Example&criticality=2";
    assert_eq!(
        request(&router, "POST", "/requirements", data).await.0,
        StatusCode::SEE_OTHER
    );
    let (status, html) = request(&router, "GET", "/requirements", "").await;
    assert_eq!(status, StatusCode::OK);
    assert!(!html.contains("<script>alert(1)</script>"));
    assert!(html.contains("alert(1)"));
}
