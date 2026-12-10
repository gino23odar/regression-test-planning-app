use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
};
use rusqlite::Connection;
use testpilot::{
    domain::{export, impact::analyze, regression::rank},
    persistence::{database, demo, regression, requirements},
    web,
};
use tower::ServiceExt;

fn fixture() -> (tempfile::TempDir, Connection, Router) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("demo.db");
    database::initialize(&path).unwrap();
    let conn = database::connect(&path).unwrap();
    (dir, conn, web::router(path))
}

async fn request(router: &Router, method: &str, form: &str) -> (StatusCode, String) {
    let mut builder = Request::builder().method(method).uri("/regression");
    if method == "POST" {
        builder = builder.header(header::CONTENT_TYPE, "application/x-www-form-urlencoded");
    }
    let response = router
        .clone()
        .oneshot(builder.body(Body::from(form.to_owned())).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 256 * 1024).await.unwrap();
    (status, String::from_utf8(bytes.to_vec()).unwrap())
}

fn decode_csv(html: &str) -> String {
    let (_, tail) = html
        .split_once("href=\"data:text/csv;charset=utf-8,")
        .unwrap();
    let (encoded, _) = tail.split_once('"').unwrap();
    let mut decoded = Vec::new();
    let mut chars = encoded.bytes();
    while let Some(byte) = chars.next() {
        if byte == b'%' {
            let first = char::from(chars.next().unwrap()).to_digit(16).unwrap();
            let second = char::from(chars.next().unwrap()).to_digit(16).unwrap();
            decoded.push((first * 16 + second) as u8);
        } else {
            decoded.push(byte);
        }
    }
    String::from_utf8(decoded).unwrap()
}

#[tokio::test]
async fn downloaded_csv_matches_rendered_demo_plan() {
    let (_dir, mut conn, router) = fixture();
    demo::seed(&mut conn).unwrap();
    let data = regression::load(&conn).unwrap();
    let root = data.graph.requirements[0].id;
    let entries = analyze(&data.graph.requirements, &data.graph.dependencies, &[root]).unwrap();
    let plan = rank(&entries, &data.tests, &data.links);
    let (status, html) = request(&router, "POST", &format!("changed_{root}=1")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("download=\"testpilot-regression.csv\""));
    assert!(html.contains("Ranked tests: 6"));
    assert!(html.contains("Coverage gaps: 2"));
    let mut previous = 0;
    for row in &plan.tests {
        let position = html.find(&format!(">{}</a>", row.test_case.code)).unwrap();
        assert!(position > previous);
        previous = position;
        assert!(html.contains(&row.reason()));
    }
    assert!(html.contains("R01 → R02 → R03"));
    assert!(html.contains("<td>R04</td>"));
    assert!(html.contains("<td>R06</td>"));
    assert_eq!(decode_csv(&html), export::serialize(&plan, &entries));
}

#[tokio::test]
async fn download_requires_a_valid_analysis_but_allows_gap_only_plan() {
    let (_dir, mut conn, router) = fixture();
    demo::seed(&mut conn).unwrap();
    let (_, html) = request(&router, "GET", "").await;
    assert!(!html.contains("download=\"testpilot-regression.csv\""));
    for form in ["", "changed_9999=1"] {
        let (status, html) = request(&router, "POST", form).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
        assert!(!html.contains("download=\"testpilot-regression.csv\""));
    }
    let gap = requirements::list(&conn)
        .unwrap()
        .into_iter()
        .find(|r| r.code == "R04")
        .unwrap();
    let (status, html) = request(&router, "POST", &format!("changed_{}=1", gap.id)).await;
    assert_eq!(status, StatusCode::OK);
    assert!(html.contains("Ranked tests: 0"));
    assert!(decode_csv(&html).contains(r#""gap","","R04""#));
}

#[tokio::test]
async fn download_remains_original_snapshot_after_edit() {
    let (_dir, mut conn, router) = fixture();
    demo::seed(&mut conn).unwrap();
    let root = requirements::list(&conn).unwrap()[0].id;
    let form = format!("changed_{root}=1");
    let (status, old_html) = request(&router, "POST", &form).await;
    assert_eq!(status, StatusCode::OK);
    let old_csv = decode_csv(&old_html);
    conn.execute("UPDATE test_cases SET status='pass' WHERE code='T01'", [])
        .unwrap();
    let (status, new_html) = request(&router, "POST", &form).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(decode_csv(&old_html), old_csv);
    let new_csv = decode_csv(&new_html);
    assert_ne!(new_csv, old_csv);
    assert!(old_csv.contains(r#""test","1","T01""#));
    assert!(new_csv.contains(r#""test","1","T03""#));
}
