use super::AppState;
use crate::persistence::database;
use askama::Template;
use axum::{
    http::StatusCode,
    response::{Html, IntoResponse, Response},
};
use rusqlite::Connection;

#[derive(Debug)]
pub(super) enum WebError {
    Missing(&'static str),
    Database(rusqlite::Error),
    Task(tokio::task::JoinError),
    Render(askama::Error),
}

impl IntoResponse for WebError {
    fn into_response(self) -> Response {
        if let Self::Missing(message) = &self {
            return (StatusCode::NOT_FOUND, *message).into_response();
        }
        match &self {
            Self::Database(error) => tracing::error!(%error, "Database operation failed"),
            Self::Task(error) => tracing::error!(%error, "Database task failed"),
            Self::Render(error) => tracing::error!(%error, "Template rendering failed"),
            Self::Missing(_) => {}
        }
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Could not complete the request.",
        )
            .into_response()
    }
}

pub(super) type WebResult = Result<Response, WebError>;

pub(super) async fn db<T, F>(state: AppState, operation: F) -> Result<T, WebError>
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

pub(super) fn render(page: impl Template, status: StatusCode) -> WebResult {
    let html = page.render().map_err(WebError::Render)?;
    Ok((status, Html(html)).into_response())
}
