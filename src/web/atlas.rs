use std::collections::HashSet;

use askama::Template;
use axum::{
    Json, Router,
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    routing::get,
};
use serde::Serialize;

use super::{
    AppState,
    common::{WebError, WebResult, db, render},
};
use crate::persistence::regression::{self, RegressionData};

#[derive(Template)]
#[template(path = "atlas.html")]
struct AtlasPage;

#[derive(Serialize)]
struct AtlasNode {
    key: String,
    kind: &'static str,
    code: String,
    title: String,
    edit_url: String,
    covered: Option<bool>,
    status: Option<&'static str>,
    description: Option<String>,
    criticality: Option<u8>,
    steps: Option<String>,
    expected_result: Option<String>,
}

#[derive(Serialize)]
struct AtlasEdge {
    source: String,
    target: String,
    kind: &'static str,
}

#[derive(Serialize)]
struct AtlasGraph {
    nodes: Vec<AtlasNode>,
    edges: Vec<AtlasEdge>,
}

fn requirement_key(id: i64) -> String {
    format!("requirement:{id}")
}

fn test_key(id: i64) -> String {
    format!("test:{id}")
}

impl From<RegressionData> for AtlasGraph {
    fn from(data: RegressionData) -> Self {
        let covered: HashSet<_> = data.links.iter().map(|link| link.requirement_id).collect();
        let mut nodes = Vec::new();
        for requirement in data.graph.requirements {
            nodes.push(AtlasNode {
                key: requirement_key(requirement.id),
                kind: "requirement",
                code: requirement.code,
                title: requirement.title,
                edit_url: format!("/requirements/{}/edit", requirement.id),
                covered: Some(covered.contains(&requirement.id)),
                status: None,
                description: Some(requirement.description),
                criticality: Some(requirement.criticality),
                steps: None,
                expected_result: None,
            });
        }
        for test in data.tests {
            nodes.push(AtlasNode {
                key: test_key(test.id),
                kind: "test",
                code: test.code,
                title: test.title,
                edit_url: format!("/test-cases/{}/edit", test.id),
                covered: None,
                status: Some(test.status.as_str()),
                description: None,
                criticality: None,
                steps: Some(test.steps),
                expected_result: Some(test.expected_result),
            });
        }
        let mut edges = Vec::new();
        for dependency in data.graph.dependencies {
            edges.push(AtlasEdge {
                source: requirement_key(dependency.prerequisite_id),
                target: requirement_key(dependency.dependent_id),
                kind: "dependency",
            });
        }
        for link in data.links {
            edges.push(AtlasEdge {
                source: requirement_key(link.requirement_id),
                target: test_key(link.test_case_id),
                kind: "association",
            });
        }
        Self { nodes, edges }
    }
}

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/atlas", get(show))
        .route("/api/atlas", get(graph))
        .route("/api/atlas/impact/{id}", get(impact))
}

async fn show() -> WebResult {
    render(AtlasPage, StatusCode::OK)
}

async fn graph(State(state): State<AppState>) -> Result<Json<AtlasGraph>, WebError> {
    let data = db(state, regression::load).await?;
    Ok(Json(data.into()))
}

#[derive(Serialize)]
struct AtlasImpact {
    root: String,
    requirements: Vec<String>,
    tests: Vec<String>,
}

async fn impact(State(state): State<AppState>, Path(id): Path<i64>) -> WebResult {
    let data = db(state, regression::load).await?;
    if !data.graph.requirements.iter().any(|r| r.id == id) {
        return Err(WebError::Missing("Requirement not found."));
    }
    let entries = match crate::domain::impact::analyze(
        &data.graph.requirements,
        &data.graph.dependencies,
        &[id],
    ) {
        Ok(entries) => entries,
        Err(_) => {
            return Ok((
                StatusCode::INTERNAL_SERVER_ERROR,
                "Could not analyse impact.",
            )
                .into_response());
        }
    };
    let affected: HashSet<_> = entries.iter().map(|entry| entry.requirement.id).collect();
    let mut tests: Vec<_> = data
        .links
        .iter()
        .filter(|link| affected.contains(&link.requirement_id))
        .map(|link| link.test_case_id)
        .collect();
    tests.sort_unstable();
    tests.dedup();
    Ok(Json(AtlasImpact {
        root: requirement_key(id),
        requirements: entries
            .iter()
            .map(|entry| requirement_key(entry.requirement.id))
            .collect(),
        tests: tests.into_iter().map(test_key).collect(),
    })
    .into_response())
}
