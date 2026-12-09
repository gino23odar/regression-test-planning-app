use askama::Template;
use axum::{Router, extract::State, http::StatusCode, routing::get};

use super::{
    AppState,
    common::{WebResult, db, render},
};
use crate::{
    domain::coverage::{CoverageReport, summarize},
    persistence::coverage,
};

#[derive(Template)]
#[template(path = "coverage.html")]
struct CoveragePage {
    report: CoverageReport,
    percentage: String,
}

pub(super) fn routes() -> Router<AppState> {
    Router::new().route("/coverage", get(show))
}

async fn show(State(state): State<AppState>) -> WebResult {
    let data = db(state, coverage::load).await?;
    let report = summarize(
        data.requirements,
        &data.test_cases,
        data.linked_requirement_ids,
    );
    let percentage = report
        .percentage()
        .map_or_else(|| "N/A".to_owned(), |value| format!("{value:.1}%"));
    render(CoveragePage { report, percentage }, StatusCode::OK)
}
