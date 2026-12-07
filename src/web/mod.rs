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

pub fn router() -> Router {
    Router::new()
        .route("/", get(index))
        .route("/health", get(health))
        .route("/static/css/styles.css", get(styles))
        .fallback(not_found)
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

async fn not_found() -> (StatusCode, &'static str) {
    (StatusCode::NOT_FOUND, "Page not found.")
}
