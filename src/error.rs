//! Unified application error type with `IntoResponse` implementation.

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

/// All errors that can occur within the application.
#[derive(Debug)]
pub enum AppError {
    /// Wraps a raw SQLx database error (always maps to 500).
    Database(sqlx::Error),
    /// Authentication failure (maps to 401).
    AuthError(String),
    /// Resource not found (maps to 404).
    NotFound(String),
    /// Caller supplied invalid input (maps to 400).
    BadRequest(String),
    /// Catch-all internal error (maps to 500).
    Internal(String),
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AppError::Database(_) => write!(f, "A database error occurred"),
            AppError::AuthError(msg) => write!(f, "{}", msg),
            AppError::NotFound(msg) => write!(f, "{}", msg),
            AppError::BadRequest(msg) => write!(f, "{}", msg),
            AppError::Internal(msg) => write!(f, "{}", msg),
        }
    }
}

impl std::error::Error for AppError {}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        AppError::Database(err)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match &self {
            AppError::Database(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "A database error occurred".to_string(),
            ),
            AppError::AuthError(msg) => (StatusCode::UNAUTHORIZED, msg.clone()),
            AppError::NotFound(msg) => (StatusCode::NOT_FOUND, msg.clone()),
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg.clone()),
            AppError::Internal(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg.clone()),
        };

        let body = Json(json!({ "error": message }));
        (status, body).into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::to_bytes;
    use axum::response::IntoResponse;

    async fn body_json(resp: Response) -> serde_json::Value {
        let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        serde_json::from_slice(&bytes).unwrap()
    }

    #[tokio::test]
    async fn test_app_error_database_returns_500() {
        let err = AppError::Database(sqlx::Error::RowNotFound);
        let resp = err.into_response();
        assert_eq!(resp.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let json = body_json(resp).await;
        let msg = json["error"].as_str().unwrap();
        assert!(!msg.is_empty());
        assert!(!msg.contains("RowNotFound"));
    }

    #[tokio::test]
    async fn test_app_error_auth_error_returns_401() {
        let err = AppError::AuthError("Invalid credentials".to_string());
        let resp = err.into_response();
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
        let json = body_json(resp).await;
        assert_eq!(json["error"], "Invalid credentials");
    }

    #[tokio::test]
    async fn test_app_error_not_found_returns_404() {
        let err = AppError::NotFound("Todo not found".to_string());
        let resp = err.into_response();
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
        let json = body_json(resp).await;
        assert_eq!(json["error"], "Todo not found");
    }

    #[tokio::test]
    async fn test_app_error_bad_request_returns_400() {
        let err = AppError::BadRequest("Title is required".to_string());
        let resp = err.into_response();
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
        let json = body_json(resp).await;
        assert_eq!(json["error"], "Title is required");
    }

    #[tokio::test]
    async fn test_app_error_internal_returns_500() {
        let err = AppError::Internal("Something went wrong".to_string());
        let resp = err.into_response();
        assert_eq!(resp.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let json = body_json(resp).await;
        assert_eq!(json["error"], "Something went wrong");
    }

    #[tokio::test]
    async fn test_app_error_from_sqlx_error() {
        let sqlx_err = sqlx::Error::RowNotFound;
        let app_err = AppError::from(sqlx_err);
        assert!(matches!(app_err, AppError::Database(_)));
        let resp = app_err.into_response();
        assert_eq!(resp.status(), StatusCode::INTERNAL_SERVER_ERROR);
    }

    #[tokio::test]
    async fn test_app_error_json_content_type() {
        let err = AppError::NotFound("test".to_string());
        let resp = err.into_response();
        let ct = resp.headers().get("content-type").unwrap();
        assert!(ct.to_str().unwrap().contains("application/json"));
    }
}