use askama::Template;
use axum::{
    Form, Router,
    extract::{Path, State},
    http::StatusCode,
    response::{Html, IntoResponse, Redirect, Response},
    routing::get,
};
use rusqlite::Connection;
use serde::Deserialize;

use super::AppState;
use crate::{
    domain::requirement::{Requirement, RequirementInput},
    persistence::{database, requirements as repo},
};

#[derive(Template)]
#[template(path = "requirements/list.html")]
struct ListPage {
    requirements: Vec<Requirement>,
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

#[derive(Debug)]
enum WebError {
    Missing,
    Database(rusqlite::Error),
    Task(tokio::task::JoinError),
    Render(askama::Error),
}

impl IntoResponse for WebError {
    fn into_response(self) -> Response {
        if matches!(&self, Self::Missing) {
            return (StatusCode::NOT_FOUND, "Requirement not found.").into_response();
        }
        match &self {
            Self::Database(error) => {
                tracing::error!(%error, "Requirement database operation failed")
            }
            Self::Task(error) => tracing::error!(%error, "Database task failed"),
            Self::Render(error) => tracing::error!(%error, "Template rendering failed"),
            Self::Missing => {}
        }
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Could not complete the request.",
        )
            .into_response()
    }
}

type WebResult = Result<Response, WebError>;

async fn db<T, F>(state: AppState, operation: F) -> Result<T, WebError>
where
    T: Send + 'static,
    F: FnOnce(&Connection) -> rusqlite::Result<T> + Send + 'static,
{
    tokio::task::spawn_blocking(move || {
        let connection = database::connect(&state.db_path)?;
        operation(&connection)
    })
    .await
    .map_err(WebError::Task)?
    .map_err(WebError::Database)
}

fn render(page: impl Template, status: StatusCode) -> WebResult {
    let html = page.render().map_err(WebError::Render)?;
    Ok((status, Html(html)).into_response())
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
            requirements: db(state, repo::list).await?,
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
        .ok_or(WebError::Missing)?;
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
        Ok(false) => Err(WebError::Missing),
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
        .ok_or(WebError::Missing)?;
    render(DeletePage { requirement }, StatusCode::OK)
}

async fn delete(State(state): State<AppState>, Path(id): Path<i64>) -> WebResult {
    if !db(state, move |conn| repo::delete(conn, id)).await? {
        return Err(WebError::Missing);
    }
    Ok(Redirect::to("/requirements").into_response())
}
