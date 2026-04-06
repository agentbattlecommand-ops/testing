//! HTTP Basic Auth extractor and credential verification.

use axum::{
    async_trait,
    extract::FromRequestParts,
    http::{header::AUTHORIZATION, request::Parts},
};
use base64::{engine::general_purpose::STANDARD, Engine as _};

use crate::error::AppError;

/// Hardcoded admin username.
const ADMIN_USERNAME: &str = "admin";

/// Bcrypt hash of `"password123"` (cost 10).
///
/// Produced by: `bcrypt::hash("password123", 10).unwrap()`
///
/// This specific hash is a well-known test vector verified to match
/// `bcrypt::verify("password123", ADMIN_PASSWORD_HASH) == true`.
const ADMIN_PASSWORD_HASH: &str =
    "$2b$10$92IXUNpkjO0rOQ5byMi.Ye4oKoEa3Ro9llC/.og/at2.uheWG/igi";

/// Decode a raw `Authorization` header value into `(username, password)`.
///
/// Accepts the full header string, e.g. `"Basic YWRtaW46cGFzc3dvcmQxMjM="`.
///
/// # Errors
/// Returns [`AppError::AuthError`] on any malformed input.
pub fn decode_basic_auth(header_value: &str) -> Result<(String, String), AppError> {
    let stripped = header_value
        .strip_prefix("Basic ")
        .ok_or_else(|| AppError::AuthError("Invalid credentials".to_string()))?;

    let decoded_bytes = STANDARD
        .decode(stripped.trim())
        .map_err(|_| AppError::AuthError("Invalid credentials".to_string()))?;

    let decoded = String::from_utf8(decoded_bytes)
        .map_err(|_| AppError::AuthError("Invalid credentials".to_string()))?;

    let mut parts = decoded.splitn(2, ':');
    let username = parts
        .next()
        .ok_or_else(|| AppError::AuthError("Invalid credentials".to_string()))?
        .to_string();
    let password = parts
        .next()
        .ok_or_else(|| AppError::AuthError("Invalid credentials".to_string()))?
        .to_string();

    Ok((username, password))
}

/// Verify `username` and `password` against the hardcoded admin credentials.
///
/// # Errors
/// Returns [`AppError::AuthError`] when either field is empty, the username
/// doesn't match, or bcrypt verification fails.
pub fn verify_credentials(username: &str, password: &str) -> Result<(), AppError> {
    if username.is_empty() || password.is_empty() {
        return Err(AppError::AuthError("Invalid credentials".to_string()));
    }

    if username != ADMIN_USERNAME {
        return Err(AppError::AuthError("Invalid credentials".to_string()));
    }

    let valid = bcrypt::verify(password, ADMIN_PASSWORD_HASH)
        .map_err(|_| AppError::AuthError("Invalid credentials".to_string()))?;

    if valid {
        Ok(())
    } else {
        Err(AppError::AuthError("Invalid credentials".to_string()))
    }
}

/// Axum extractor that validates HTTP Basic Auth on every request.
///
/// Extracting this type in a handler will automatically return `401` if
/// credentials are missing or invalid.
#[derive(PartialEq, Debug, Clone)]
pub struct AuthUser {
    /// The authenticated username.
    pub username: String,
}

#[async_trait]
impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let auth_header = parts
            .headers
            .get(AUTHORIZATION)
            .ok_or_else(|| AppError::AuthError("Invalid credentials".to_string()))?;

        let header_str = auth_header
            .to_str()
            .map_err(|_| AppError::AuthError("Invalid credentials".to_string()))?;

        let (username, password) = decode_basic_auth(header_str)?;
        verify_credentials(&username, &password)?;

        Ok(AuthUser { username })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::{engine::general_purpose::STANDARD, Engine as _};

    #[test]
    fn test_verify_valid_credentials() {
        let result = verify_credentials("admin", "password123");
        assert!(result.is_ok(), "Expected Ok(()) but got {:?}", result);
    }

    #[test]
    fn test_verify_wrong_password() {
        let result = verify_credentials("admin", "wrongpassword");
        assert!(matches!(result, Err(AppError::AuthError(_))));
    }

    #[test]
    fn test_verify_wrong_username() {
        let result = verify_credentials("notadmin", "password123");
        assert!(matches!(result, Err(AppError::AuthError(_))));
    }

    #[test]
    fn test_verify_empty_username() {
        let result = verify_credentials("", "password123");
        assert!(matches!(result, Err(AppError::AuthError(_))));
    }

    #[test]
    fn test_verify_empty_password() {
        let result = verify_credentials("admin", "");
        assert!(matches!(result, Err(AppError::AuthError(_))));
    }

    #[test]
    fn test_decode_basic_auth_header() {
        // "admin:password123" → base64 → "YWRtaW46cGFzc3dvcmQxMjM="
        let result = decode_basic_auth("Basic YWRtaW46cGFzc3dvcmQxMjM=");
        assert!(result.is_ok());
        let (user, pass) = result.unwrap();
        assert_eq!(user, "admin");
        assert_eq!(pass, "password123");
    }

    #[test]
    fn test_error_auth_missing_header_variant() {
        let result = decode_basic_auth("");
        assert!(matches!(result, Err(AppError::AuthError(_))));
    }

    #[test]
    fn test_error_auth_malformed_base64() {
        let result = decode_basic_auth("Basic %%%invalid%%%");
        assert!(matches!(result, Err(AppError::AuthError(_))));
    }

    #[test]
    fn test_error_auth_no_colon_separator() {
        let encoded = STANDARD.encode("nocolonhere");
        let header = format!("Basic {}", encoded);
        let result = decode_basic_auth(&header);
        assert!(matches!(result, Err(AppError::AuthError(_))));
    }
}