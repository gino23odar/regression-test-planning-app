mod atlas;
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
    http::{StatusCode, header},
    response::Html,
    routing::get,
};

use crate::error::RenderError;

#[derive(Template)]
#[template(path = "index.html")]
struct IndexTemplate {
    version: &'static str,
}

#[derive(Clone)]
pub struct AppState {
    pub db_path: PathBuf,
}

pub fn router(db_path: PathBuf) -> Router {
    Router::new()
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
        .with_state(AppState { db_path })
}

async fn index() -> Result<Html<String>, RenderError> {
    let page = IndexTemplate {
        version: env!("CARGO_PKG_VERSION"),
    };
    page.render().map(Html).map_err(RenderError)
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
