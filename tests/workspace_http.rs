use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use testpilot::{
    domain::{requirement::RequirementInput, test_case::TestCaseInput},
    persistence::{database, relationships, requirements, test_cases},
    web,
};
use tower::ServiceExt;

#[tokio::test]
async fn overview_uses_current_workspace_coverage_and_outcomes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("testpilot.db");
    database::initialize(&path).unwrap();
    let conn = database::connect(&path).unwrap();
    let r = requirements::create(
        &conn,
        &RequirementInput::parse("R01", "Payment", "Description", "3").unwrap(),
    )
    .unwrap();
    requirements::create(
        &conn,
        &RequirementInput::parse("R02", "Receipt", "Description", "1").unwrap(),
    )
    .unwrap();
    let t = test_cases::create(
        &conn,
        &TestCaseInput::parse("T01", "Test payment", "Steps", "Expected", "fail").unwrap(),
    )
    .unwrap();
    test_cases::create(
        &conn,
        &TestCaseInput::parse("T02", "Test receipt", "Steps", "Expected", "pass").unwrap(),
    )
    .unwrap();
    relationships::link_test(&conn, r, t).unwrap();
    let router = web::router(path);
    for (percentage, gaps) in [("50.0%", "1"), ("0.0%", "2")] {
        let response = router
            .clone()
            .oneshot(Request::builder().uri("/").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        let body = to_bytes(response.into_body(), 64 * 1024).await.unwrap();
        let html = std::str::from_utf8(&body).unwrap();
        assert!(html.contains(r#"id="dashboard-requirements">2</p>"#));
        assert!(html.contains(r#"id="dashboard-tests">2</p>"#));
        assert!(html.contains(&format!(r#"id="dashboard-coverage">{percentage}</p>"#)));
        assert!(html.contains(&format!(r#"id="dashboard-gaps">{gaps}</p>"#)));
        assert!(html.contains(r#"id="dashboard-fail">1</dd>"#));
        assert!(html.contains(r#"id="dashboard-pass">1</dd>"#));
        if gaps == "1" {
            assert!(relationships::unlink_test(&conn, r, t).unwrap());
        }
    }
}
