use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
};
use testpilot::{
    persistence::{database, test_cases as repo},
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

const VALID: &str =
    "code=T1&title=Authorise+payment&steps=Enter+card&expected_result=Approved&status=not+run";

#[tokio::test]
async fn lists_creates_and_updates_outcomes() {
    let (dir, router) = fixture();
    let (status, html) = request(&router, "GET", "/test-cases", "").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("No test cases yet"));
    let (status, html) = request(&router, "GET", "/test-cases/new", "").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("for=\"status\""));
    assert!(html.contains("value=\"not run\" selected"));
    assert_eq!(
        request(&router, "POST", "/test-cases", VALID).await.0,
        StatusCode::SEE_OTHER
    );
    let connection = database::connect(&dir.path().join("testpilot.db")).unwrap();
    let id = repo::list(&connection).unwrap()[0].id;
    let edit = format!("/test-cases/{id}/edit");
    let (status, html) = request(&router, "GET", &edit, "").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("Authorise payment"));
    assert_eq!(
        request(
            &router,
            "POST",
            &edit,
            "code=T1&title=Confirm+payment&steps=Enter+card&expected_result=Approved&status=fail"
        )
        .await
        .0,
        StatusCode::SEE_OTHER
    );
    let (_, html) = request(&router, "GET", &edit, "").await;
    assert!(html.contains("value=\"fail\" selected"));
    let (status, html) = request(&router, "GET", "/test-cases", "").await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("Confirm payment"));
    assert!(html.contains("fail"));
    assert_eq!(
        repo::get(&connection, id).unwrap().unwrap().status.as_str(),
        "fail"
    );
}

#[tokio::test]
async fn rejects_duplicate_and_invalid_cases() {
    let (dir, router) = fixture();
    assert_eq!(
        request(&router, "POST", "/test-cases", VALID).await.0,
        StatusCode::SEE_OTHER
    );
    let (status, html) = request(&router, "POST", "/test-cases", VALID).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert!(html.contains("already exists"));
    let (status, html) = request(
        &router,
        "POST",
        "/test-cases",
        "code=T2&title=Invalid&steps=Enter+card&expected_result=Approved&status=unknown",
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(html.contains("Status must be"));
    assert_eq!(
        request(&router, "POST", "/test-cases", "code=T2&status=pass")
            .await
            .0,
        StatusCode::UNPROCESSABLE_ENTITY
    );
    let connection = database::connect(&dir.path().join("testpilot.db")).unwrap();
    assert_eq!(repo::list(&connection).unwrap().len(), 1);
}

#[tokio::test]
async fn confirms_deletion_and_handles_missing_cases() {
    let (dir, router) = fixture();
    assert_eq!(
        request(&router, "POST", "/test-cases", VALID).await.0,
        StatusCode::SEE_OTHER
    );
    let connection = database::connect(&dir.path().join("testpilot.db")).unwrap();
    let id = repo::list(&connection).unwrap()[0].id;
    let path = format!("/test-cases/{id}/delete");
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
    let edit = format!("/test-cases/{id}/edit");
    assert_eq!(
        request(&router, "GET", &edit, "").await.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        request(&router, "POST", &edit, VALID).await.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        request(&router, "POST", &path, "").await.0,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn escapes_test_case_html() {
    let (_dir, router) = fixture();
    let data = "code=T1&title=%3Cscript%3Ealert%281%29%3C%2Fscript%3E&steps=Enter+card&expected_result=Approved&status=pass";
    assert_eq!(
        request(&router, "POST", "/test-cases", data).await.0,
        StatusCode::SEE_OTHER
    );
    let (status, html) = request(&router, "GET", "/test-cases", "").await;
    assert_eq!(status, StatusCode::OK);
    assert!(!html.contains("<script>alert(1)</script>"));
    assert!(html.contains("alert(1)"));
}
