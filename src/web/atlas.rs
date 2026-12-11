use std::collections::HashSet;

use askama::Template;
use axum::{Json, Router, extract::State, http::StatusCode, routing::get};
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
}

async fn show() -> WebResult {
    render(AtlasPage, StatusCode::OK)
}

async fn graph(State(state): State<AppState>) -> Result<Json<AtlasGraph>, WebError> {
    let data = db(state, regression::load).await?;
    Ok(Json(data.into()))
}
