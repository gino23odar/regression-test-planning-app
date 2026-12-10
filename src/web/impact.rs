use std::collections::{HashMap, HashSet};

use askama::Template;
use axum::{Form, Router, extract::State, http::StatusCode, routing::get};

use super::{
    AppState,
    common::{WebResult, db, render},
};
use crate::{
    domain::{
        impact::{ImpactEntry, analyze},
        requirement::Requirement,
    },
    persistence::impact,
};

pub(super) struct Choice {
    pub(super) requirement: Requirement,
    pub(super) selected: bool,
}

#[derive(Template)]
#[template(path = "impact.html")]
struct ImpactPage {
    choices: Vec<Choice>,
    entries: Vec<ImpactEntry>,
    analyzed: bool,
    error: String,
}

pub(super) fn routes() -> Router<AppState> {
    Router::new().route("/impact", get(show).post(calculate))
}

// Unique field names allow multiple checkboxes without repeated form keys.
// The values are only selection markers; IDs are validated against the snapshot.
pub(super) fn parse_selection(fields: HashMap<String, String>) -> Result<Vec<i64>, &'static str> {
    let mut ids = Vec::new();
    for (key, value) in fields {
        let id = key
            .strip_prefix("changed_")
            .and_then(|raw| raw.parse::<i64>().ok())
            .filter(|id| *id > 0 && value == "1")
            .ok_or("Invalid requirement selection.")?;
        ids.push(id);
    }
    ids.sort_unstable();
    ids.dedup();
    Ok(ids)
}

pub(super) fn choices(requirements: Vec<Requirement>, selected: &[i64]) -> Vec<Choice> {
    let selected: HashSet<_> = selected.iter().copied().collect();
    requirements
        .into_iter()
        .map(|requirement| Choice {
            selected: selected.contains(&requirement.id),
            requirement,
        })
        .collect()
}

async fn show(State(state): State<AppState>) -> WebResult {
    let data = db(state, impact::load).await?;
    render(
        ImpactPage {
            choices: choices(data.requirements, &[]),
            entries: Vec::new(),
            analyzed: false,
            error: String::new(),
        },
        StatusCode::OK,
    )
}

async fn calculate(
    State(state): State<AppState>,
    Form(fields): Form<HashMap<String, String>>,
) -> WebResult {
    let data = db(state, impact::load).await?;
    let selected = match parse_selection(fields) {
        Ok(ids) => ids,
        Err(error) => {
            return render(
                ImpactPage {
                    choices: choices(data.requirements, &[]),
                    entries: Vec::new(),
                    analyzed: false,
                    error: error.to_owned(),
                },
                StatusCode::UNPROCESSABLE_ENTITY,
            );
        }
    };
    let result = analyze(&data.requirements, &data.dependencies, &selected);
    let (entries, analyzed, error, status) = match result {
        Ok(entries) => (entries, true, String::new(), StatusCode::OK),
        Err(error) => (
            Vec::new(),
            false,
            error.to_owned(),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
    };
    render(
        ImpactPage {
            choices: choices(data.requirements, &selected),
            entries,
            analyzed,
            error,
        },
        status,
    )
}
