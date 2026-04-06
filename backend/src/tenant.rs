//! Tenant (organisation) handlers and service layer.

use axum::{extract::State, http::StatusCode, response::IntoResponse, Extension, Json};
use chrono::Utc;
use uuid::Uuid;

use crate::{
    error::AppError,
    models::{Claims, CreateTenantPayload, Tenant},
    state::AppState,
};

/// Validate a [`CreateTenantPayload`].
fn validate_create_tenant(payload: &CreateTenantPayload) -> Result<(), AppError> {
    if payload.name.trim().is_empty() {
        return Err(AppError::Validation("name is required".into()));
    }
    if payload.name.len() > 200 {
        return Err(AppError::Validation(
            "name must be 200 characters or fewer".into(),
        ));
    }
    Ok(())
}

/// `POST /api/v1/organizations` — create a new tenant/organisation.
///
/// The authenticated user becomes the owner.
pub async fn create_tenant_handler(
    Extension(claims): Extension<Claims>,
    State(state): State<AppState>,
    Json(payload): Json<CreateTenantPayload>,
) -> Result<impl IntoResponse, AppError> {
    validate_create_tenant(&payload)?;

    let now = Utc::now();
    let id = Uuid::new_v4();

    let tenant = sqlx::query_as!(
        Tenant,
        r#"
        INSERT INTO tenants (id, name, owner_id, created_at, updated_at)
        VALUES ($1, $2, $3, $4, $5)
        RETURNING id, name, owner_id, created_at, updated_at
        "#,
        id,
        payload.name.trim(),
        claims.sub,
        now,
        now,
    )
    .fetch_one(&state.pool)
    .await?;

    Ok((StatusCode::CREATED, Json(tenant)))
}

/// `GET /api/v1/organizations` — list organisations owned by the current user.
pub async fn list_tenants_handler(
    Extension(claims): Extension<Claims>,
    State(state): State<AppState>,
) -> Result<Json<Vec<Tenant>>, AppError> {
    let tenants = sqlx::query_as!(
        Tenant,
        "SELECT id, name, owner_id, created_at, updated_at FROM tenants WHERE owner_id = $1 ORDER BY created_at ASC",
        claims.sub,
    )
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(tenants))
}

/// `GET /api/v1/organizations/:id` — get a single tenant by id.
pub async fn get_tenant_handler(
    Extension(claims): Extension<Claims>,
    State(state): State<AppState>,
    axum::extract::Path(tenant_id): axum::extract::Path<Uuid>,
) -> Result<Json<Tenant>, AppError> {
    let tenant = sqlx::query_as!(
        Tenant,
        "SELECT id, name, owner_id, created_at, updated_at FROM tenants WHERE id = $1 AND owner_id = $2",
        tenant_id,
        claims.sub,
    )
    .fetch_optional(&state.pool)
    .await?
    .ok_or(AppError::NotFound)?;

    Ok(Json(tenant))
}