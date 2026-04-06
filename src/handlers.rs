//! HTTP request handlers for all Todo endpoints.

use axum::{
    extract::{Extension, Path},
    http::StatusCode,
    Json,
};
use serde_json::json;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::{
    auth::AuthUser,
    db,
    error::AppError,
    models::{CreateTodo, Todo, UpdateTodo},
};

/// `GET /health` — Returns `200 {"status":"healthy"}`. No auth required.
pub async fn health_check() -> Json<serde_json::Value> {
    Json(json!({ "status": "healthy" }))
}

/// `POST /todos` — Create a new todo. Returns `201 Created` + Todo JSON.
pub async fn create_todo(
    _auth: AuthUser,
    Extension(pool): Extension<SqlitePool>,
    Json(payload): Json<CreateTodo>,
) -> Result<(StatusCode, Json<Todo>), AppError> {
    let todo = db::create_todo(&pool, payload).await?;
    Ok((StatusCode::CREATED, Json(todo)))
}

/// `GET /todos` — List all todos. Returns `200 OK` + JSON array.
pub async fn list_todos(
    _auth: AuthUser,
    Extension(pool): Extension<SqlitePool>,
) -> Result<Json<Vec<Todo>>, AppError> {
    let todos = db::list_todos(&pool).await?;
    Ok(Json(todos))
}

/// `GET /todos/:id` — Retrieve a single todo by UUID.
///
/// Returns `200` with the todo or `404` if not found.
pub async fn get_todo(
    _auth: AuthUser,
    Path(id): Path<Uuid>,
    Extension(pool): Extension<SqlitePool>,
) -> Result<Json<Todo>, AppError> {
    let todo = db::get_todo_by_id(&pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Todo not found".to_string()))?;

    Ok(Json(todo))
}

/// `PUT /todos/:id` — Update an existing todo (partial update).
pub async fn update_todo(
    _auth: AuthUser,
    Path(id): Path<Uuid>,
    Extension(pool): Extension<SqlitePool>,
    Json(payload): Json<UpdateTodo>,
) -> Result<Json<Todo>, AppError> {
    let todo = db::update_todo(&pool, id, payload).await?;
    Ok(Json(todo))
}

/// `DELETE /todos/:id` — Delete a todo. Returns `204 No Content`.
pub async fn delete_todo(
    _auth: AuthUser,
    Path(id): Path<Uuid>,
    Extension(pool): Extension<SqlitePool>,
) -> Result<StatusCode, AppError> {
    db::delete_todo(&pool, id).await?;
    Ok(StatusCode::NO_CONTENT)
}