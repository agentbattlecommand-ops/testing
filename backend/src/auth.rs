//! Authentication handlers, JWT utilities, and password hashing.

use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use axum::{
    extract::State,
    http::{header, HeaderMap},
    response::{IntoResponse, Response},
    Extension, Json,
};
use chrono::Utc;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    error::AppError,
    models::{
        Claims, CreateTenantPayload, LoginPayload, RegisterPayload, SwitchTenantPayload, Tenant,
        User, UserResponse,
    },
    state::AppState,
};

// ─────────────────────── Password utilities ───────────────────────

/// Hash a plain-text password using Argon2id.
///
/// # Errors
/// Returns [`AppError::Validation`] if the password is empty.
/// Returns [`AppError::Internal`] if the Argon2 hashing fails.
pub fn hash_password(password: &str) -> Result<String, AppError> {
    if password.is_empty() {
        return Err(AppError::Validation(
            "password must not be empty".to_string(),
        ));
    }
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let hash = argon2
        .hash_password(password.as_bytes(), &salt)
        .map_err(|e| AppError::Internal(e.to_string()))?
        .to_string();
    Ok(hash)
}

/// Verify a plain-text password against a stored Argon2 hash.
///
/// Returns `Ok(true)` on match, `Ok(false)` on mismatch.
///
/// # Errors
/// Returns [`AppError::Internal`] if the stored hash is malformed.
pub fn verify_password(password: &str, hash: &str) -> Result<bool, AppError> {
    let parsed_hash = PasswordHash::new(hash)
        .map_err(|e| AppError::Internal(format!("invalid password hash: {e}")))?;
    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok())
}

// ─────────────────────── JWT utilities ───────────────────────

/// Encode a [`Claims`] struct into a signed JWT string.
///
/// # Errors
/// Returns [`AppError::Jwt`] if encoding fails.
pub fn encode_jwt(claims: &Claims, secret: &str) -> Result<String, AppError> {
    let token = encode(
        &Header::default(),
        claims,
        &EncodingKey::from_secret(secret.as_bytes()),
    )?;
    Ok(token)
}

/// Decode and validate a JWT string into [`Claims`].
///
/// # Errors
/// Returns [`AppError::Unauthorized`] if the token is expired.
/// Returns [`AppError::Jwt`] for any other JWT error.
pub fn decode_jwt(token: &str, secret: &str) -> Result<Claims, AppError> {
    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::default(),
    )
    .map_err(|e| {
        use jsonwebtoken::errors::ErrorKind;
        match e.kind() {
            ErrorKind::ExpiredSignature => AppError::Unauthorized,
            _ => AppError::Jwt(e),
        }
    })?;
    Ok(token_data.claims)
}

// ─────────────────────── Payload validation ───────────────────────

/// Validate a [`RegisterPayload`].
///
/// # Errors
/// Returns [`AppError::Validation`] on invalid email or short password.
pub fn validate_register_payload(payload: &RegisterPayload) -> Result<(), AppError> {
    if payload.email.trim().is_empty() || !payload.email.contains('@') {
        return Err(AppError::Validation("email is required and must be valid".into()));
    }
    if payload.password.len() < 8 {
        return Err(AppError::Validation(
            "password must be at least 8 characters".into(),
        ));
    }
    if payload.name.trim().is_empty() {
        return Err(AppError::Validation("name is required".into()));
    }
    Ok(())
}

// ─────────────────────── Cookie builder ───────────────────────

/// Build a `Set-Cookie` header value for the `__session` cookie.
pub fn build_session_cookie(token: &str, domain: &str, secure: bool) -> String {
    let secure_flag = if secure { "; Secure" } else { "" };
    format!(
        "__session={token}; HttpOnly{secure_flag}; SameSite=Strict; Path=/; Domain={domain}"
    )
}

// ─────────────────────── Handlers ───────────────────────

/// `POST /api/v1/auth/register` — create a new user account.
pub async fn register_handler(
    State(state): State<AppState>,
    Json(payload): Json<RegisterPayload>,
) -> Result<Json<UserResponse>, AppError> {
    validate_register_payload(&payload)?;

    // Check for duplicate email
    let existing = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM users WHERE email = $1",
    )
    .bind(&payload.email)
    .fetch_one(&state.pool)
    .await?;

    if existing > 0 {
        return Err(AppError::Validation(
            "email is already registered".to_string(),
        ));
    }

    let password_hash = hash_password(&payload.password)?;
    let now = Utc::now();
    let id = Uuid::new_v4();

    let user = sqlx::query_as!(
        User,
        r#"
        INSERT INTO users (id, email, name, password_hash, created_at, updated_at)
        VALUES ($1, $2, $3, $4, $5, $6)
        RETURNING id, email, name, password_hash, created_at, updated_at
        "#,
        id,
        payload.email.trim(),
        payload.name.trim(),
        password_hash,
        now,
        now,
    )
    .fetch_one(&state.pool)
    .await?;

    Ok(Json(UserResponse::from(user)))
}

/// `POST /api/v1/auth/login` — authenticate a user and set the session cookie.
pub async fn login_handler(
    State(state): State<AppState>,
    Json(payload): Json<LoginPayload>,
) -> Result<Response, AppError> {
    if payload.email.trim().is_empty() {
        return Err(AppError::Validation("email is required".into()));
    }
    if payload.password.is_empty() {
        return Err(AppError::Validation("password is required".into()));
    }

    let user = sqlx::query_as!(
        User,
        "SELECT id, email, name, password_hash, created_at, updated_at FROM users WHERE email = $1",
        payload.email.trim(),
    )
    .fetch_optional(&state.pool)
    .await?
    .ok_or(AppError::InvalidCredentials)?;

    let valid = verify_password(&payload.password, &user.password_hash)?;
    if !valid {
        return Err(AppError::InvalidCredentials);
    }

    let now = Utc::now();
    let claims = Claims {
        sub: user.id,
        tenant_id: None,
        exp: (now.timestamp() + state.config.jwt_expiry_secs) as usize,
        iat: now.timestamp() as usize,
    };
    let token = encode_jwt(&claims, &state.config.jwt_secret)?;
    let cookie = build_session_cookie(&token, &state.config.cookie_domain, false);

    let user_resp = UserResponse::from(user);
    let body = serde_json::to_string(&user_resp)
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let response = axum::response::Response::builder()
        .status(200)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::SET_COOKIE, cookie)
        .body(axum::body::Body::from(body))
        .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(response)
}

/// `GET /api/v1/auth/me` — return the current user profile.
pub async fn me_handler(
    Extension(claims): Extension<Claims>,
    State(state): State<AppState>,
) -> Result<Json<UserResponse>, AppError> {
    let user = sqlx::query_as!(
        User,
        "SELECT id, email, name, password_hash, created_at, updated_at FROM users WHERE id = $1",
        claims.sub,
    )
    .fetch_optional(&state.pool)
    .await?
    .ok_or(AppError::NotFound)?;

    Ok(Json(UserResponse::from(user)))
}

/// `POST /api/v1/auth/switch-tenant` — re-issue a JWT with the chosen `tenant_id`.
pub async fn switch_tenant_handler(
    Extension(claims): Extension<Claims>,
    State(state): State<AppState>,
    Json(payload): Json<SwitchTenantPayload>,
) -> Result<Response, AppError> {
    // Verify the user is a member of the tenant (owner check for simplicity)
    let membership = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM tenants WHERE id = $1 AND owner_id = $2",
    )
    .bind(payload.tenant_id)
    .bind(claims.sub)
    .fetch_one(&state.pool)
    .await?;

    if membership == 0 {
        return Err(AppError::Forbidden);
    }

    let now = Utc::now();
    let new_claims = Claims {
        sub: claims.sub,
        tenant_id: Some(payload.tenant_id),
        exp: (now.timestamp() + state.config.jwt_expiry_secs) as usize,
        iat: now.timestamp() as usize,
    };
    let token = encode_jwt(&new_claims, &state.config.jwt_secret)?;
    let cookie = build_session_cookie(&token, &state.config.cookie_domain, false);

    let response = axum::response::Response::builder()
        .status(200)
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::SET_COOKIE, cookie)
        .body(axum::body::Body::from(r#"{"message":"tenant switched"}"#))
        .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(response)
}

// ─────────────────────── Unit tests ───────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    #[test]
    fn test_password_hash_and_verify_roundtrip() {
        let password = "C0mpl3x!Pass#2024";
        let hash = hash_password(password).expect("hash should succeed");
        assert_ne!(hash, password, "hash must differ from plain text");
        let ok = verify_password(password, &hash).expect("verify should succeed");
        assert!(ok, "correct password must verify");
    }

    #[test]
    fn test_password_verify_wrong_password_fails() {
        let password = "correct_password";
        let wrong = "wrong_password";
        let hash = hash_password(password).expect("hash");
        let result = verify_password(wrong, &hash);
        match result {
            Ok(valid) => assert!(!valid, "wrong password must not verify"),
            Err(AppError::InvalidCredentials) => {} // also acceptable
            Err(e) => panic!("unexpected error: {e}"),
        }
    }

    #[test]
    fn test_password_hash_empty_string() {
        let result = hash_password("");
        assert!(result.is_err());
        match result {
            Err(AppError::Validation(msg)) => {
                assert!(
                    msg.contains("password"),
                    "error message should mention password, got: {msg}"
                );
            }
            Err(e) => panic!("expected Validation error, got: {e}"),
            Ok(_) => panic!("empty password must not produce a valid hash"),
        }
    }

    #[test]
    fn test_jwt_encode_decode_roundtrip() {
        let secret = "test_secret_key_at_least_32_bytes!!";
        let user_id = Uuid::new_v4();
        let tenant_id = Uuid::new_v4();
        let exp = (Utc::now() + Duration::hours(1)).timestamp() as usize;
        let iat = Utc::now().timestamp() as usize;

        let claims = Claims {
            sub: user_id,
            tenant_id: Some(tenant_id),
            exp,
            iat,
        };

        let token = encode_jwt(&claims, secret).expect("encode");
        let decoded = decode_jwt(&token, secret).expect("decode");

        assert_eq!(decoded.sub, user_id);
        assert_eq!(decoded.tenant_id, Some(tenant_id));
        assert_eq!(decoded.exp, exp);
    }

    #[test]
    fn test_jwt_decode_expired_token() {
        let secret = "test_secret_key_at_least_32_bytes!!";
        let claims = Claims {
            sub: Uuid::new_v4(),
            tenant_id: None,
            exp: (Utc::now() - Duration::hours(1)).timestamp() as usize,
            iat: (Utc::now() - Duration::hours(2)).timestamp() as usize,
        };
        let token = encode_jwt(&claims, secret).expect("encode");
        let result = decode_jwt(&token, secret);
        assert!(matches!(result, Err(AppError::Unauthorized)), "expired token must return Unauthorized");
    }

    #[test]
    fn test_jwt_decode_wrong_secret() {
        let secret_a = "secret_a_32_bytes_long_enough!!!";
        let secret_b = "secret_b_32_bytes_long_enough!!!";
        let claims = Claims {
            sub: Uuid::new_v4(),
            tenant_id: None,
            exp: (Utc::now() + Duration::hours(1)).timestamp() as usize,
            iat: Utc::now().timestamp() as usize,
        };
        let token = encode_jwt(&claims, secret_a).expect("encode");
        let result = decode_jwt(&token, secret_b);
        assert!(
            matches!(result, Err(AppError::Jwt(_)) | Err(AppError::Unauthorized)),
            "wrong secret must fail"
        );
    }

    #[test]
    fn test_jwt_decode_malformed_token() {
        let result = decode_jwt("not.a.valid.jwt.at.all", "any_secret_32_bytes_long!!!!!!!!");
        assert!(result.is_err(), "malformed token must return error");
    }

    #[test]
    fn test_claims_without_tenant_id() {
        let secret = "test_secret_key_at_least_32_bytes!!";
        let claims = Claims {
            sub: Uuid::new_v4(),
            tenant_id: None,
            exp: (Utc::now() + Duration::hours(1)).timestamp() as usize,
            iat: Utc::now().timestamp() as usize,
        };
        let token = encode_jwt(&claims, secret).expect("encode");
        let decoded = decode_jwt(&token, secret).expect("decode");
        assert!(decoded.tenant_id.is_none());
    }

    #[test]
    fn test_register_payload_validation_missing_email() {
        let payload = RegisterPayload {
            email: "".to_string(),
            password: "ValidPass123!".to_string(),
            name: "Test".to_string(),
        };
        let result = validate_register_payload(&payload);
        assert!(result.is_err());
        match result {
            Err(AppError::Validation(msg)) => {
                assert!(msg.contains("email"), "error should mention email, got: {msg}");
            }
            _ => panic!("expected Validation error"),
        }
    }

    #[test]
    fn test_register_payload_validation_short_password() {
        let payload = RegisterPayload {
            email: "user@test.com".to_string(),
            password: "ab".to_string(),
            name: "Test".to_string(),
        };
        let result = validate_register_payload(&payload);
        assert!(result.is_err());
        match result {
            Err(AppError::Validation(msg)) => {
                assert!(msg.contains("password"), "error should mention password, got: {msg}");
            }
            _ => panic!("expected Validation error"),
        }
    }
}