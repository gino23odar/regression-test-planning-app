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
    domain::test_case::{TestCase, TestCaseInput},
    persistence::{relationships, test_cases as repo},
};

#[derive(Template)]
#[template(path = "test_cases/list.html")]
struct ListPage {
    test_cases: Vec<TestCaseRow>,
}

struct TestCaseRow {
    test_case: TestCase,
    linked_requirements: String,
}

#[derive(Template)]
#[template(path = "test_cases/form.html")]
struct FormPage {
    heading: &'static str,
    action: String,
    fields: TestCaseForm,
    error: String,
}

#[derive(Template)]
#[template(path = "test_cases/delete.html")]
struct DeletePage {
    test_case: TestCase,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct TestCaseForm {
    code: String,
    title: String,
    steps: String,
    expected_result: String,
    status: String,
}

impl From<TestCase> for TestCaseForm {
    fn from(value: TestCase) -> Self {
        Self {
            code: value.code,
            title: value.title,
            steps: value.steps,
            expected_result: value.expected_result,
            status: value.status.to_string(),
        }
    }
}

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/test-cases", get(list).post(create))
        .route("/test-cases/new", get(new_form))
        .route("/test-cases/{id}/edit", get(edit_form).post(update))
        .route("/test-cases/{id}/delete", get(delete_form).post(delete))
}

fn form(id: Option<i64>, fields: TestCaseForm, error: &str, status: StatusCode) -> WebResult {
    let (heading, action) = match id {
        Some(id) => ("Edit test case", format!("/test-cases/{id}/edit")),
        None => ("New test case", "/test-cases".to_owned()),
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
            test_cases: db(state, |conn| {
                let links = relationships::list_test_links(conn)?;
                Ok(repo::list(conn)?
                    .into_iter()
                    .map(|test_case| {
                        let linked_requirements = links
                            .iter()
                            .filter(|link| link.test_case_id == test_case.id)
                            .map(|link| link.requirement_code.as_str())
                            .collect::<Vec<_>>()
                            .join(", ");
                        TestCaseRow {
                            test_case,
                            linked_requirements,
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
        TestCaseForm {
            status: "not run".to_owned(),
            ..Default::default()
        },
        "",
        StatusCode::OK,
    )
}

async fn edit_form(State(state): State<AppState>, Path(id): Path<i64>) -> WebResult {
    let test_case = db(state, move |conn| repo::get(conn, id))
        .await?
        .ok_or(WebError::Missing("Test case not found."))?;
    form(Some(id), test_case.into(), "", StatusCode::OK)
}

async fn create(State(state): State<AppState>, Form(fields): Form<TestCaseForm>) -> WebResult {
    save(state, None, fields).await
}

async fn update(
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Form(fields): Form<TestCaseForm>,
) -> WebResult {
    save(state, Some(id), fields).await
}

async fn save(state: AppState, id: Option<i64>, fields: TestCaseForm) -> WebResult {
    let input = match TestCaseInput::parse(
        &fields.code,
        &fields.title,
        &fields.steps,
        &fields.expected_result,
        &fields.status,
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
        Ok(true) => Ok(Redirect::to("/test-cases").into_response()),
        Ok(false) => Err(WebError::Missing("Test case not found.")),
        Err(WebError::Database(rusqlite::Error::SqliteFailure(error, _)))
            if error.extended_code == rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE =>
        {
            form(
                id,
                fields,
                "A test case with this code already exists.",
                StatusCode::CONFLICT,
            )
        }
        Err(error) => Err(error),
    }
}

async fn delete_form(State(state): State<AppState>, Path(id): Path<i64>) -> WebResult {
    let test_case = db(state, move |conn| repo::get(conn, id))
        .await?
        .ok_or(WebError::Missing("Test case not found."))?;
    render(DeletePage { test_case }, StatusCode::OK)
}

async fn delete(State(state): State<AppState>, Path(id): Path<i64>) -> WebResult {
    if !db(state, move |conn| repo::delete(conn, id)).await? {
        return Err(WebError::Missing("Test case not found."));
    }
    Ok(Redirect::to("/test-cases").into_response())
}
