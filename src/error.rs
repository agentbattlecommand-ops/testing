//! Application-level error type with [`axum::response::IntoResponse`] support.

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
};
use uuid::Uuid;

/// All errors that can be produced by the application layer.
#[derive(Debug)]
pub enum AppError {
    /// The requested task does not exist.
    TaskNotFound(Uuid),
    /// The caller supplied invalid data.
    InvalidInput(String),
    /// An unexpected internal error occurred.
    Internal(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            AppError::TaskNotFound(id) => (
                StatusCode::NOT_FOUND,
                format!("Task not found: {id}"),
            )
                .into_response(),
            AppError::InvalidInput(msg) => {
                (StatusCode::BAD_REQUEST, msg).into_response()
            }
            AppError::Internal(msg) => {
                (StatusCode::INTERNAL_SERVER_ERROR, msg).into_response()
            }
        }
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AppError::TaskNotFound(id) => write!(f, "Task not found: {id}"),
            AppError::InvalidInput(msg) => write!(f, "Invalid input: {msg}"),
            AppError::Internal(msg) => write!(f, "Internal error: {msg}"),
        }
    }
}

impl std::error::Error for AppError {}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::response::IntoResponse;
    use http_body_util::BodyExt;

    async fn body_string(resp: axum::response::Response) -> String {
        let bytes = resp
            .into_body()
            .collect()
            .await
            .expect("collect body")
            .to_bytes();
        String::from_utf8(bytes.to_vec()).expect("utf8 body")
    }

    #[tokio::test]
    async fn test_app_error_task_not_found_into_response() {
        let err = AppError::TaskNotFound(Uuid::nil());
        let resp = err.into_response();
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
        let body = body_string(resp).await;
        assert!(
            body.contains("00000000-0000-0000-0000-000000000000"),
            "body: {body}"
        );
    }

    #[tokio::test]
    async fn test_app_error_invalid_input_into_response() {
        let err = AppError::InvalidInput("Title cannot be empty".into());
        let resp = err.into_response();
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
        let body = body_string(resp).await;
        assert!(body.contains("Title cannot be empty"), "body: {body}");
    }

    #[tokio::test]
    async fn test_app_error_internal_into_response() {
        let err = AppError::Internal("Something broke".into());
        let resp = err.into_response();
        assert_eq!(resp.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let body = body_string(resp).await;
        assert!(!body.is_empty(), "body should not be empty");
    }

    #[test]
    fn test_app_error_debug_format() {
        let err = AppError::TaskNotFound(Uuid::nil());
        let s = format!("{:?}", err);
        assert!(s.contains("TaskNotFound"), "debug: {s}");
    }
}