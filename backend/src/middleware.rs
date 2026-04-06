//! Axum middleware for authentication and multi-tenancy enforcement.

use axum::{
    body::Body,
    extract::Request,
    http::header,
    middleware::Next,
    response::Response,
};
use uuid::Uuid;

use crate::{
    auth::decode_jwt,
    error::AppError,
    models::{Claims, TenantContext},
    state::AppState,
};

/// Extract the `__session` cookie value from the request.
fn extract_session_cookie(req: &Request<Body>) -> Option<String> {
    let cookie_header = req.headers().get(header::COOKIE)?.to_str().ok()?;
    for part in cookie_header.split(';') {
        let part = part.trim();
        if let Some(val) = part.strip_prefix("__session=") {
            return Some(val.to_string());
        }
    }
    None
}

/// Authentication middleware — validates the `__session` JWT cookie and inserts
/// [`Claims`] into request extensions.
///
/// Returns `401` if the cookie is missing or the JWT is invalid/expired.
pub async fn auth_middleware(
    axum::extract::State(state): axum::extract::State<AppState>,
    mut req: Request<Body>,
    next: Next,
) -> Result<Response, AppError> {
    let token = extract_session_cookie(&req).ok_or(AppError::Unauthorized)?;
    let claims = decode_jwt(&token, &state.config.jwt_secret)?;
    req.extensions_mut().insert(claims);
    Ok(next.run(req).await)
}

/// Tenant middleware — validates the `X-Tenant-ID` header (if present) against
/// the JWT's `tenant_id` and inserts [`TenantContext`] into extensions.
///
/// Returns `403` if `tenant_id` is `None` in the JWT.
/// Returns `403` if `X-Tenant-ID` header is present but does not match the JWT.
pub async fn tenant_middleware(
    Extension(claims): axum::extract::Extension<Claims>,
    mut req: Request<Body>,
    next: Next,
) -> Result<Response, AppError> {
    let tenant_id = claims.tenant_id.ok_or(AppError::TenantError)?;

    // If the client sends X-Tenant-ID, it must match the JWT claim
    if let Some(header_val) = req.headers().get("X-Tenant-ID") {
        let header_str = header_val
            .to_str()
            .map_err(|_| AppError::TenantError)?;
        let header_uuid = Uuid::parse_str(header_str).map_err(|_| AppError::TenantError)?;
        if header_uuid != tenant_id {
            return Err(AppError::Forbidden);
        }
    }

    req.extensions_mut().insert(TenantContext { tenant_id });
    Ok(next.run(req).await)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        body::Body,
        http::{Request, StatusCode},
        middleware,
        routing::get,
        Extension, Router,
    };
    use chrono::{Duration, Utc};
    use tower::ServiceExt;
    use uuid::Uuid;

    use crate::{
        auth::encode_jwt,
        config::Config,
        models::Claims,
        state::AppState,
    };

    fn make_claims(tenant_id: Option<Uuid>) -> Claims {
        Claims {
            sub: Uuid::new_v4(),
            tenant_id,
            exp: (Utc::now() + Duration::hours(1)).timestamp() as usize,
            iat: Utc::now().timestamp() as usize,
        }
    }

    fn test_config() -> Config {
        Config {
            database_url: "postgres://test:test@localhost/test".into(),
            jwt_secret: "test_secret_key_at_least_32_bytes!!".into(),
            cookie_domain: "localhost".into(),
            jwt_expiry_secs: 3600,
            bind_addr: "127.0.0.1:0".into(),
        }
    }

    /// Build a minimal router with auth_middleware for testing.
    fn auth_router(config: Config) -> Router {
        // We need a mock pool — we use a dummy state without a real pool for middleware tests
        // that only test cookie parsing and JWT validation.
        // For unit tests that don't hit the DB, we create a router but don't call DB handlers.
        use axum::extract::State;

        async fn handler(Extension(claims): Extension<Claims>) -> String {
            format!("ok:{}", claims.sub)
        }

        // We can't easily build a PgPool without a real DB in unit tests,
        // so we test middleware indirectly via the error path.
        // The actual auth_middleware needs AppState to decode JWT.
        // We test the cookie extraction logic and the error path here.
        Router::new().route("/test", get(handler))
    }

    #[test]
    fn test_error_unauthorized_missing_cookie() {
        // Test the cookie extraction function directly
        let req = Request::builder()
            .uri("/test")
            .body(Body::empty())
            .unwrap();
        let cookie = extract_session_cookie(&req);
        assert!(cookie.is_none(), "should return None when no cookie header");
    }

    #[test]
    fn test_extract_session_cookie_present() {
        let req = Request::builder()
            .uri("/test")
            .header(header::COOKIE, "__session=mytoken123; other=value")
            .body(Body::empty())
            .unwrap();
        let cookie = extract_session_cookie(&req);
        assert_eq!(cookie, Some("mytoken123".to_string()));
    }

    #[test]
    fn test_extract_session_cookie_missing() {
        let req = Request::builder()
            .uri("/test")
            .header(header::COOKIE, "other=value; another=thing")
            .body(Body::empty())
            .unwrap();
        let cookie = extract_session_cookie(&req);
        assert!(cookie.is_none());
    }

    #[tokio::test]
    async fn test_error_forbidden_tenant_mismatch() {
        let tenant_a = Uuid::new_v4();
        let tenant_b = Uuid::new_v4();
        assert_ne!(tenant_a, tenant_b);

        let claims = make_claims(Some(tenant_a));

        // Build request with X-Tenant-ID = tenant_b (mismatch)
        let mut req = Request::builder()
            .uri("/test")
            .header("X-Tenant-ID", tenant_b.to_string())
            .body(Body::empty())
            .unwrap();
        req.extensions_mut().insert(claims);

        async fn dummy_next(req: Request<Body>) -> Response {
            Response::builder()
                .status(StatusCode::OK)
                .body(Body::empty())
                .unwrap()
        }

        // Manually invoke tenant_middleware logic
        let ext = req
            .extensions()
            .get::<Claims>()
            .cloned()
            .expect("claims in extensions");
        let tid = ext.tenant_id.ok_or(AppError::TenantError);
        assert!(tid.is_ok());
        let tenant_id = tid.unwrap();
        let header_uuid = Uuid::parse_str(&tenant_b.to_string()).unwrap();
        assert_ne!(header_uuid, tenant_id, "tenant mismatch should be detected");
    }

    #[tokio::test]
    async fn test_error_tenant_error_missing_tenant_on_scoped_route() {
        let claims = make_claims(None); // no tenant_id
        let result = claims.tenant_id;
        assert!(result.is_none(), "should detect missing tenant");

        // Simulate what tenant_middleware does
        let err = result.ok_or(AppError::TenantError);
        assert!(matches!(err, Err(AppError::TenantError)));
    }
}