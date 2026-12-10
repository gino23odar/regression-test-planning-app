use std::collections::HashMap;

use askama::Template;
use axum::{Form, Router, extract::State, http::StatusCode, routing::get};

use super::{
    AppState,
    common::{WebResult, db, render},
    impact::{Choice, choices, parse_selection},
};
use crate::{
    domain::{
        export,
        impact::{ImpactEntry, analyze},
        regression::{RegressionPlan, rank},
    },
    persistence::regression,
};

#[derive(Template)]
#[template(path = "regression.html")]
struct RegressionPage {
    choices: Vec<Choice>,
    entries: Vec<ImpactEntry>,
    plan: RegressionPlan,
    analyzed: bool,
    error: String,
    csv_url: String,
}

pub(super) fn routes() -> Router<AppState> {
    Router::new().route("/regression", get(show).post(calculate))
}

async fn show(State(state): State<AppState>) -> WebResult {
    let data = db(state, regression::load).await?;
    render(
        RegressionPage {
            choices: choices(data.graph.requirements, &[]),
            entries: Vec::new(),
            plan: RegressionPlan::default(),
            analyzed: false,
            error: String::new(),
            csv_url: String::new(),
        },
        StatusCode::OK,
    )
}

async fn calculate(
    State(state): State<AppState>,
    Form(fields): Form<HashMap<String, String>>,
) -> WebResult {
    let data = db(state, regression::load).await?;
    let (selected, result) = match parse_selection(fields) {
        Ok(ids) => {
            let result = analyze(&data.graph.requirements, &data.graph.dependencies, &ids);
            (ids, result)
        }
        Err(error) => (Vec::new(), Err(error)),
    };
    let (entries, plan, analyzed, error, status) = match result {
        Ok(entries) => {
            let plan = rank(&entries, &data.tests, &data.links);
            (entries, plan, true, String::new(), StatusCode::OK)
        }
        Err(error) => (
            Vec::new(),
            RegressionPlan::default(),
            false,
            error.to_owned(),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
    };
    let csv_url = if analyzed {
        export::download_url(&export::serialize(&plan, &entries))
    } else {
        String::new()
    };
    render(
        RegressionPage {
            choices: choices(data.graph.requirements, &selected),
            entries,
            plan,
            analyzed,
            error,
            csv_url,
        },
        status,
    )
}
