//! Centralised error type for SaaS Forge.
//!
//! All handler and service functions return `Result<T, AppError>`.

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

/// Application-wide error type.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// Authentication credentials are wrong.
    #[error("Invalid credentials")]
    InvalidCredentials,

    /// Request lacks valid authentication.
    #[error("Unauthorized")]
    Unauthorized,

    /// Authenticated but not permitted to access the resource.
    #[error("Forbidden")]
    Forbidden,

    /// Tenant context is missing or the tenant_id does not match the JWT claim.
    #[error("Tenant mismatch or missing")]
    TenantError,

    /// Requested resource does not exist.
    #[error("Resource not found")]
    NotFound,

    /// A database-level error occurred.
    #[error("Database error")]
    Database(#[from] sqlx::Error),

    /// A JWT encode/decode error occurred.
    #[error("JWT error")]
    Jwt(#[from] jsonwebtoken::errors::Error),

    /// Input validation failed.
    #[error("Validation error: {0}")]
    Validation(String),

    /// Generic internal error (do not expose details to the client).
    #[error("Internal server error")]
    Internal(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match &self {
            AppError::InvalidCredentials => {
                (StatusCode::UNAUTHORIZED, "Invalid credentials".to_string())
            }
            AppError::Unauthorized => (StatusCode::UNAUTHORIZED, "Unauthorized".to_string()),
            AppError::Forbidden => (StatusCode::FORBIDDEN, "Forbidden".to_string()),
            AppError::TenantError => {
                (StatusCode::FORBIDDEN, "Tenant mismatch or missing".to_string())
            }
            AppError::NotFound => (StatusCode::NOT_FOUND, "Resource not found".to_string()),
            AppError::Database(_) => {
                // Never expose raw SQL error text to the client
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "Internal server error".to_string(),
                )
            }
            AppError::Jwt(_) => (StatusCode::UNAUTHORIZED, "Unauthorized".to_string()),
            AppError::Validation(msg) => (
                StatusCode::BAD_REQUEST,
                format!("Validation error: {msg}"),
            ),
            AppError::Internal(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Internal server error".to_string(),
            ),
        };

        let body = Json(json!({ "error": message }));
        (status, body).into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::to_bytes;

    async fn body_json(resp: Response) -> serde_json::Value {
        let (_, body) = resp.into_parts();
        let bytes = to_bytes(body, usize::MAX).await.unwrap();
        serde_json::from_slice(&bytes).unwrap()
    }

    #[tokio::test]
    async fn test_app_error_into_response_invalid_credentials() {
        let resp = AppError::InvalidCredentials.into_response();
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
        let json = body_json(resp).await;
        assert_eq!(json["error"], "Invalid credentials");
    }

    #[tokio::test]
    async fn test_app_error_into_response_unauthorized() {
        let resp = AppError::Unauthorized.into_response();
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
        let json = body_json(resp).await;
        assert_eq!(json["error"], "Unauthorized");
    }

    #[tokio::test]
    async fn test_app_error_into_response_forbidden() {
        let resp = AppError::Forbidden.into_response();
        assert_eq!(resp.status(), StatusCode::FORBIDDEN);
        let json = body_json(resp).await;
        assert_eq!(json["error"], "Forbidden");
    }

    #[tokio::test]
    async fn test_app_error_into_response_tenant_error() {
        let resp = AppError::TenantError.into_response();
        assert_eq!(resp.status(), StatusCode::FORBIDDEN);
        let json = body_json(resp).await;
        assert_eq!(json["error"], "Tenant mismatch or missing");
    }

    #[tokio::test]
    async fn test_app_error_into_response_not_found() {
        let resp = AppError::NotFound.into_response();
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
        let json = body_json(resp).await;
        assert_eq!(json["error"], "Resource not found");
    }

    #[tokio::test]
    async fn test_app_error_into_response_validation() {
        let resp = AppError::Validation("email is required".into()).into_response();
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
        let json = body_json(resp).await;
        assert_eq!(json["error"], "Validation error: email is required");
    }

    #[tokio::test]
    async fn test_app_error_into_response_database_does_not_leak_details() {
        let resp = AppError::Database(sqlx::Error::RowNotFound).into_response();
        assert_eq!(resp.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let json = body_json(resp).await;
        assert_eq!(json["error"], "Internal server error");
        // Ensure raw SQL text is not present
        let body_str = json.to_string();
        assert!(!body_str.contains("RowNotFound"));
    }

    #[test]
    fn test_error_jwt_from_conversion() {
        // Produce a real jsonwebtoken error by decoding garbage
        use jsonwebtoken::{decode, DecodingKey, Validation};
        use crate::models::Claims;

        let result = decode::<Claims>(
            "not.a.valid.token",
            &DecodingKey::from_secret(b"secret"),
            &Validation::default(),
        );
        let jwt_err = result.unwrap_err();
        let app_err = AppError::from(jwt_err);
        assert!(matches!(app_err, AppError::Jwt(_)));
    }
}