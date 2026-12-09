use askama::Template;
use axum::{
    Form, Router,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Redirect},
    routing::{get, post},
};
use serde::Deserialize;

use super::{
    AppState,
    common::{WebError, WebResult, db, render},
};
use crate::{
    domain::{requirement::Requirement, test_case::TestCase},
    persistence::{relationships as repo, requirements, test_cases},
};

#[derive(Template)]
#[template(path = "relationships/index.html")]
struct RelationshipsPage {
    requirements: Vec<Requirement>,
    test_cases: Vec<TestCase>,
    links: Vec<repo::TestLink>,
    dependencies: Vec<repo::Dependency>,
    error: String,
}

#[derive(Deserialize)]
struct LinkForm {
    requirement_id: i64,
    test_case_id: i64,
}

#[derive(Deserialize)]
struct DependencyForm {
    dependent_id: i64,
    prerequisite_id: i64,
}

pub(super) fn routes() -> Router<AppState> {
    Router::new()
        .route("/relationships", get(index))
        .route("/relationships/test-links", post(link_test))
        .route("/relationships/test-links/remove", post(unlink_test))
        .route("/relationships/dependencies", post(add_dependency))
        .route(
            "/relationships/dependencies/remove",
            post(remove_dependency),
        )
}

async fn page(state: AppState, error: &str, status: StatusCode) -> WebResult {
    let error = error.to_owned();
    let data = db(state, move |conn| {
        Ok(RelationshipsPage {
            requirements: requirements::list(conn)?,
            test_cases: test_cases::list(conn)?,
            links: repo::list_test_links(conn)?,
            dependencies: repo::list_dependencies(conn)?,
            error,
        })
    })
    .await?;
    render(data, status)
}

async fn index(State(state): State<AppState>) -> WebResult {
    page(state, "", StatusCode::OK).await
}

async fn finish(state: AppState, result: Result<bool, WebError>) -> WebResult {
    match result {
        Ok(true) => Ok(Redirect::to("/relationships").into_response()),
        Ok(false) => page(state, "Relationship not found.", StatusCode::NOT_FOUND).await,
        Err(WebError::Database(rusqlite::Error::SqliteFailure(error, _))) => {
            match error.extended_code {
                rusqlite::ffi::SQLITE_CONSTRAINT_PRIMARYKEY
                | rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE => {
                    page(
                        state,
                        "This relationship already exists.",
                        StatusCode::CONFLICT,
                    )
                    .await
                }
                rusqlite::ffi::SQLITE_CONSTRAINT_FOREIGNKEY => {
                    page(
                        state,
                        "A selected requirement or test case no longer exists.",
                        StatusCode::NOT_FOUND,
                    )
                    .await
                }
                rusqlite::ffi::SQLITE_CONSTRAINT_CHECK => {
                    page(
                        state,
                        "A requirement cannot depend on itself.",
                        StatusCode::UNPROCESSABLE_ENTITY,
                    )
                    .await
                }
                _ => Err(WebError::Database(rusqlite::Error::SqliteFailure(
                    error, None,
                ))),
            }
        }
        Err(error) => Err(error),
    }
}

async fn link_test(State(state): State<AppState>, Form(form): Form<LinkForm>) -> WebResult {
    let result = db(state.clone(), move |conn| {
        repo::link_test(conn, form.requirement_id, form.test_case_id).map(|_| true)
    })
    .await;
    finish(state, result).await
}

async fn unlink_test(State(state): State<AppState>, Form(form): Form<LinkForm>) -> WebResult {
    let result = db(state.clone(), move |conn| {
        repo::unlink_test(conn, form.requirement_id, form.test_case_id)
    })
    .await;
    finish(state, result).await
}

async fn add_dependency(
    State(state): State<AppState>,
    Form(form): Form<DependencyForm>,
) -> WebResult {
    if form.dependent_id == form.prerequisite_id {
        return page(
            state,
            "A requirement cannot depend on itself.",
            StatusCode::UNPROCESSABLE_ENTITY,
        )
        .await;
    }
    let result = db(state.clone(), move |conn| {
        repo::add_dependency(conn, form.dependent_id, form.prerequisite_id).map(|_| true)
    })
    .await;
    finish(state, result).await
}

async fn remove_dependency(
    State(state): State<AppState>,
    Form(form): Form<DependencyForm>,
) -> WebResult {
    let result = db(state.clone(), move |conn| {
        repo::remove_dependency(conn, form.dependent_id, form.prerequisite_id)
    })
    .await;
    finish(state, result).await
}
