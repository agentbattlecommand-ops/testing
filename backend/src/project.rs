//! Project handlers — tenant-scoped CRUD.

use axum::{extract::State, http::StatusCode, response::IntoResponse, Extension, Json};
use chrono::Utc;
use uuid::Uuid;

use crate::{
    error::AppError,
    models::{Claims, CreateProject, Project, TenantContext},
    state::AppState,
};

/// Validate a [`CreateProject`] payload.
///
/// # Errors
/// Returns [`AppError::Validation`] if `name` is empty or exceeds 255 characters.
pub fn validate_create_project(payload: &CreateProject) -> Result<(), AppError> {
    if payload.name.trim().is_empty() {
        return Err(AppError::Validation("name is required".into()));
    }
    if payload.name.len() > 255 {
        return Err(AppError::Validation(
            "name must be 255 characters or fewer".into(),
        ));
    }
    Ok(())
}

/// `POST /api/v1/projects` — create a new project scoped to the current tenant.
pub async fn create_project(
    Extension(claims): Extension<Claims>,
    Extension(ctx): Extension<TenantContext>,
    State(state): State<AppState>,
    Json(payload): Json<CreateProject>,
) -> Result<impl IntoResponse, AppError> {
    validate_create_project(&payload)?;

    let now = Utc::now();
    let id = Uuid::new_v4();

    let project = sqlx::query_as!(
        Project,
        r#"
        INSERT INTO projects (id, name, description, tenant_id, owner_id, created_at, updated_at)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        RETURNING id, name, description, tenant_id, owner_id, created_at, updated_at
        "#,
        id,
        payload.name.trim(),
        payload.description.as_deref(),
        ctx.tenant_id,
        claims.sub,
        now,
        now,
    )
    .fetch_one(&state.pool)
    .await?;

    Ok((StatusCode::CREATED, Json(project)))
}

/// `GET /api/v1/projects` — list all projects for the current tenant.
pub async fn list_projects(
    Extension(claims): Extension<Claims>,
    Extension(ctx): Extension<TenantContext>,
    State(state): State<AppState>,
) -> Result<Json<Vec<Project>>, AppError> {
    let _ = claims; // claims available for audit; tenant enforced by ctx
    let projects = sqlx::query_as!(
        Project,
        r#"
        SELECT id, name, description, tenant_id, owner_id, created_at, updated_at
        FROM projects
        WHERE tenant_id = $1
        ORDER BY created_at ASC
        "#,
        ctx.tenant_id,
    )
    .fetch_all(&state.pool)
    .await?;

    Ok(Json(projects))
}

/// `GET /api/v1/projects/:id` — get a single project by id (tenant-scoped).
pub async fn get_project(
    Extension(_claims): Extension<Claims>,
    Extension(ctx): Extension<TenantContext>,
    State(state): State<AppState>,
    axum::extract::Path(project_id): axum::extract::Path<Uuid>,
) -> Result<Json<Project>, AppError> {
    let project = sqlx::query_as!(
        Project,
        r#"
        SELECT id, name, description, tenant_id, owner_id, created_at, updated_at
        FROM projects
        WHERE id = $1 AND tenant_id = $2
        "#,
        project_id,
        ctx.tenant_id,
    )
    .fetch_optional(&state.pool)
    .await?
    .ok_or(AppError::NotFound)?;

    Ok(Json(project))
}

/// `DELETE /api/v1/projects/:id` — delete a project (tenant-scoped, owner only).
pub async fn delete_project(
    Extension(claims): Extension<Claims>,
    Extension(ctx): Extension<TenantContext>,
    State(state): State<AppState>,
    axum::extract::Path(project_id): axum::extract::Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let rows = sqlx::query!(
        "DELETE FROM projects WHERE id = $1 AND tenant_id = $2 AND owner_id = $3",
        project_id,
        ctx.tenant_id,
        claims.sub,
    )
    .execute(&state.pool)
    .await?;

    if rows.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }

    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_project_payload_validation_empty_name() {
        let payload = CreateProject {
            name: "".to_string(),
            description: None,
        };
        let result = validate_create_project(&payload);
        assert!(result.is_err());
        match result {
            Err(AppError::Validation(msg)) => {
                assert!(msg.contains("name"), "error should mention name, got: {msg}");
            }
            _ => panic!("expected Validation error"),
        }
    }

    #[test]
    fn test_create_project_payload_validation_name_too_long() {
        let payload = CreateProject {
            name: "a".repeat(256),
            description: None,
        };
        let result = validate_create_project(&payload);
        assert!(result.is_err());
        match result {
            Err(AppError::Validation(msg)) => {
                assert!(msg.contains("name"), "error should mention name, got: {msg}");
                assert!(
                    msg.contains("255") || msg.contains("fewer") || msg.contains("long"),
                    "error should reference length, got: {msg}"
                );
            }
            _ => panic!("expected Validation error"),
        }
    }
}