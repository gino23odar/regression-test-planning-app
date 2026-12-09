use askama::Template;
use axum::{
    Form, Router,
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Redirect},
    routing::get,
};
use serde::Deserialize;

use super::{
    AppState,
    common::{WebError, WebResult, db, render},
};
use crate::{
    domain::requirement::{Requirement, RequirementInput},
    persistence::{relationships, requirements as repo},
};

#[derive(Template)]
#[template(path = "requirements/list.html")]
struct ListPage {
    requirements: Vec<RequirementRow>,
}

struct RequirementRow {
    requirement: Requirement,
    linked_tests: String,
    depends_on: String,
}

#[derive(Template)]
#[template(path = "requirements/form.html")]
struct FormPage {
    heading: &'static str,
    action: String,
    fields: RequirementForm,
    error: String,
}

#[derive(Template)]
#[template(path = "requirements/delete.html")]
struct DeletePage {
    requirement: Requirement,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct RequirementForm {
    code: String,
    title: String,
    description: String,
    criticality: String,
}

impl From<Requirement> for RequirementForm {
    fn from(value: Requirement) -> Self {
        Self {
            code: value.code,
            title: value.title,
            description: value.description,
            criticality: value.criticality.to_string(),
        }
    }
}

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/requirements", get(list).post(create))
        .route("/requirements/new", get(new_form))
        .route("/requirements/{id}/edit", get(edit_form).post(update))
        .route("/requirements/{id}/delete", get(delete_form).post(delete))
}

fn form(id: Option<i64>, fields: RequirementForm, error: &str, status: StatusCode) -> WebResult {
    let (heading, action) = match id {
        Some(id) => ("Edit requirement", format!("/requirements/{id}/edit")),
        None => ("New requirement", "/requirements".to_owned()),
    };
    render(
        FormPage {
            heading,
            action,
            fields,
            error: error.to_owned(),
        },
        status,
    )
}

async fn list(State(state): State<AppState>) -> WebResult {
    render(
        ListPage {
            requirements: db(state, |conn| {
                let links = relationships::list_test_links(conn)?;
                let dependencies = relationships::list_dependencies(conn)?;
                Ok(repo::list(conn)?
                    .into_iter()
                    .map(|requirement| {
                        let linked_tests = links
                            .iter()
                            .filter(|link| link.requirement_id == requirement.id)
                            .map(|link| link.test_case_code.as_str())
                            .collect::<Vec<_>>()
                            .join(", ");
                        let depends_on = dependencies
                            .iter()
                            .filter(|edge| edge.dependent_id == requirement.id)
                            .map(|edge| edge.prerequisite_code.as_str())
                            .collect::<Vec<_>>()
                            .join(", ");
                        RequirementRow {
                            requirement,
                            linked_tests,
                            depends_on,
                        }
                    })
                    .collect())
            })
            .await?,
        },
        StatusCode::OK,
    )
}

async fn new_form() -> WebResult {
    form(
        None,
        RequirementForm {
            criticality: "2".to_owned(),
            ..Default::default()
        },
        "",
        StatusCode::OK,
    )
}

async fn edit_form(State(state): State<AppState>, Path(id): Path<i64>) -> WebResult {
    let requirement = db(state, move |conn| repo::get(conn, id))
        .await?
        .ok_or(WebError::Missing("Requirement not found."))?;
    form(Some(id), requirement.into(), "", StatusCode::OK)
}

async fn create(State(state): State<AppState>, Form(fields): Form<RequirementForm>) -> WebResult {
    save(state, None, fields).await
}

async fn update(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Form(fields): Form<RequirementForm>,
) -> WebResult {
    save(state, Some(id), fields).await
}

async fn save(state: AppState, id: Option<i64>, fields: RequirementForm) -> WebResult {
    let input = match RequirementInput::parse(
        &fields.code,
        &fields.title,
        &fields.description,
        &fields.criticality,
    ) {
        Ok(input) => input,
        Err(error) => return form(id, fields, error, StatusCode::UNPROCESSABLE_ENTITY),
    };
    let result = db(state, move |conn| match id {
        Some(id) => repo::update(conn, id, &input),
        None => repo::create(conn, &input).map(|_| true),
    })
    .await;
    match result {
        Ok(true) => Ok(Redirect::to("/requirements").into_response()),
        Ok(false) => Err(WebError::Missing("Requirement not found.")),
        Err(WebError::Database(rusqlite::Error::SqliteFailure(error, _)))
            if error.extended_code == rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE =>
        {
            form(
                id,
                fields,
                "A requirement with this code already exists.",
                StatusCode::CONFLICT,
            )
        }
        Err(error) => Err(error),
    }
}

async fn delete_form(State(state): State<AppState>, Path(id): Path<i64>) -> WebResult {
    let requirement = db(state, move |conn| repo::get(conn, id))
        .await?
        .ok_or(WebError::Missing("Requirement not found."))?;
    render(DeletePage { requirement }, StatusCode::OK)
}

async fn delete(State(state): State<AppState>, Path(id): Path<i64>) -> WebResult {
    if !db(state, move |conn| repo::delete(conn, id)).await? {
        return Err(WebError::Missing("Requirement not found."));
    }
    Ok(Redirect::to("/requirements").into_response())
}
