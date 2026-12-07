use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};

pub type BoxError = Box<dyn std::error::Error + Send + Sync>;

/// Keep template errors in server logs rather than exposing internal details
#[derive(Debug)]
pub struct RenderError(pub askama::Error);

impl IntoResponse for RenderError {
    fn into_response(self) -> Response {
        tracing::error!(error = %self.0, "Could not render template");
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Could not render the page.",
        )
            .into_response()
    }
}
