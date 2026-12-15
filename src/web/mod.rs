mod atlas;
pub mod auth;
mod common;
mod coverage;
mod impact;
mod regression;
mod relationships;
mod requirements;
mod test_cases;

use std::path::PathBuf;

use askama::Template;
use axum::{
    Router,
    extract::State,
    http::{StatusCode, header},
    middleware,
    routing::get,
};

use crate::{
    domain::coverage::{CoverageReport, summarize},
    persistence::coverage as coverage_store,
};
use common::{WebResult, db, render};

#[derive(Template)]
#[template(path = "index.html")]
struct IndexTemplate {
    version: &'static str,
    report: CoverageReport,
    percentage: String,
}

#[derive(Clone)]
pub struct AppState {
    pub db_path: PathBuf,
}

pub fn router(db_path: PathBuf) -> Router {
    router_with_access(db_path, None)
}

pub fn router_with_access(db_path: PathBuf, access: Option<auth::AccessConfig>) -> Router {
    let app = Router::new()
        .route("/", get(index))
        .route("/health", get(health))
        .route("/static/css/styles.css", get(styles))
        .route("/static/js/shell.js", get(shell_script))
        .route("/static/js/atlas.js", get(atlas_script))
        .route("/static/css/atlas.css", get(atlas_styles))
        .merge(atlas::routes())
        .merge(coverage::routes())
        .merge(impact::routes())
        .merge(regression::routes())
        .merge(requirements::routes())
        .merge(relationships::routes())
        .merge(test_cases::routes())
        .fallback(not_found)
        .with_state(AppState { db_path });

    match access {
        Some(config) => app.layer(middleware::from_fn_with_state(config, auth::authorize)),
        None => app,
    }
}

async fn index(State(state): State<AppState>) -> WebResult {
    let data = db(state, coverage_store::load).await?;
    let report = summarize(
        data.requirements,
        &data.test_cases,
        data.linked_requirement_ids,
    );
    let percentage = report
        .percentage()
        .map_or_else(|| "N/A".to_owned(), |value| format!("{value:.1}%"));
    render(
        IndexTemplate {
            version: env!("CARGO_PKG_VERSION"),
            report,
            percentage,
        },
        StatusCode::OK,
    )
}

// Liveness only: this endpoint does not check database readiness after startup
async fn health() -> &'static str {
    "ok"
}

async fn styles() -> ([(header::HeaderName, &'static str); 1], &'static str) {
    (
        [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
        include_str!("../../static/css/styles.css"),
    )
}

async fn shell_script() -> ([(header::HeaderName, &'static str); 1], &'static str) {
    (
        [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
        include_str!("../../static/js/shell.js"),
    )
}

async fn atlas_script() -> ([(header::HeaderName, &'static str); 1], &'static str) {
    (
        [(header::CONTENT_TYPE, "text/javascript; charset=utf-8")],
        include_str!("../../static/js/atlas.js"),
    )
}

async fn atlas_styles() -> ([(header::HeaderName, &'static str); 1], &'static str) {
    (
        [(header::CONTENT_TYPE, "text/css; charset=utf-8")],
        include_str!("../../static/css/atlas.css"),
    )
}

async fn not_found() -> (StatusCode, &'static str) {
    (StatusCode::NOT_FOUND, "Page not found.")
}
