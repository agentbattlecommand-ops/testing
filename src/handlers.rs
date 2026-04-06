//! Axum route handlers for the Task CRUD REST API.

use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use uuid::Uuid;

use crate::{
    error::AppError,
    models::{CreateTask, Task, UpdateTask},
    store::AppState,
};

/// `POST /tasks` — create a new task.
///
/// Returns `201 Created` with the created [`Task`] as JSON.
/// Returns `400 Bad Request` if the title is empty.
pub async fn create_task_handler(
    State(state): State<AppState>,
    Json(payload): Json<CreateTask>,
) -> Result<(StatusCode, Json<Task>), AppError> {
    let task = state.create_task(payload).await?;
    Ok((StatusCode::CREATED, Json(task)))
}

/// `GET /tasks` — list all tasks.
///
/// Returns `200 OK` with a JSON array of all current [`Task`]s.
pub async fn list_tasks_handler(
    State(state): State<AppState>,
) -> Json<Vec<Task>> {
    Json(state.list_tasks().await)
}

/// `PATCH /tasks/:id` — update a task.
///
/// Returns `200 OK` with the updated [`Task`].
/// Returns `404 Not Found` when the task UUID does not exist.
pub async fn update_task_handler(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateTask>,
) -> Result<Json<Task>, AppError> {
    let task = state.update_task(id, payload).await?;
    Ok(Json(task))
}

/// `DELETE /tasks/:id` — delete a task.
///
/// Returns `204 No Content` on success.
/// Returns `404 Not Found` when the task UUID does not exist.
pub async fn delete_task_handler(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    state.delete_task(id).await?;
    Ok(StatusCode::NO_CONTENT)
}

// ─── Handler-level unit tests (HTTP layer) ───────────────────────────────────

#[cfg(test)]
mod tests {
    use axum::{body::Body, http::Request};
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    use crate::{build_router, models::Task, store::AppState};

    fn json_request(method: &str, uri: &str, body: &str) -> Request<Body> {
        Request::builder()
            .method(method)
            .uri(uri)
            .header("content-type", "application/json")
            .body(Body::from(body.to_string()))
            .unwrap()
    }

    async fn body_bytes(resp: axum::response::Response) -> bytes::Bytes {
        resp.into_body().collect().await.unwrap().to_bytes()
    }

    // ── 35: empty title → 400 ────────────────────────────────────────────────
    #[tokio::test]
    async fn test_handler_create_task_empty_title_returns_400() {
        let app = build_router(AppState::new());
        let resp = app
            .oneshot(json_request("POST", "/tasks", r#"{"title":""}"#))
            .await
            .unwrap();
        assert_eq!(resp.status(), axum::http::StatusCode::BAD_REQUEST);
    }

    // ── 36: PATCH non-existent → 404 ─────────────────────────────────────────
    #[tokio::test]
    async fn test_handler_update_nonexistent_returns_404() {
        let app = build_router(AppState::new());
        let resp = app
            .oneshot(json_request(
                "PATCH",
                "/tasks/00000000-0000-0000-0000-000000000001",
                r#"{"title":"X"}"#,
            ))
            .await
            .unwrap();
        assert_eq!(resp.status(), axum::http::StatusCode::NOT_FOUND);
    }

    // ── 37: DELETE non-existent → 404 ────────────────────────────────────────
    #[tokio::test]
    async fn test_handler_delete_nonexistent_returns_404() {
        let app = build_router(AppState::new());
        let resp = app
            .oneshot(
                Request::builder()
                    .method("DELETE")
                    .uri("/tasks/00000000-0000-0000-0000-000000000001")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), axum::http::StatusCode::NOT_FOUND);
    }

    // ── 38: PATCH with invalid UUID → 400 ────────────────────────────────────
    #[tokio::test]
    async fn test_handler_patch_invalid_uuid_returns_400() {
        let app = build_router(AppState::new());
        let resp = app
            .oneshot(json_request(
                "PATCH",
                "/tasks/not-a-uuid",
                r#"{"title":"X"}"#,
            ))
            .await
            .unwrap();
        assert_eq!(resp.status(), axum::http::StatusCode::BAD_REQUEST);
    }

    // ── 39: malformed JSON → 400 ──────────────────────────────────────────────
    #[tokio::test]
    async fn test_handler_create_task_malformed_json_returns_400() {
        let app = build_router(AppState::new());
        let resp = app
            .oneshot(json_request("POST", "/tasks", "{invalid json!!!}"))
            .await
            .unwrap();
        assert_eq!(resp.status(), axum::http::StatusCode::BAD_REQUEST);
    }

    // ── 40: missing content-type → 400/415 ───────────────────────────────────
    #[tokio::test]
    async fn test_handler_create_task_missing_content_type_returns_400() {
        let app = build_router(AppState::new());
        let resp = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/tasks")
                    .body(Body::from(r#"{"title":"X"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = resp.status().as_u16();
        assert!(
            status == 400 || status == 415,
            "Expected 400 or 415, got {status}"
        );
    }

    // ── 41: create task success → 201 ────────────────────────────────────────
    #[tokio::test]
    async fn test_handler_create_task_success() {
        let app = build_router(AppState::new());
        let resp = app
            .oneshot(json_request(
                "POST",
                "/tasks",
                r#"{"title":"Buy milk"}"#,
            ))
            .await
            .unwrap();
        assert_eq!(resp.status(), axum::http::StatusCode::CREATED);
        let bytes = body_bytes(resp).await;
        let task: Task = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(task.title, "Buy milk");
        assert_eq!(task.status, crate::models::TaskStatus::Pending);
        assert!(!task.id.is_nil());
    }

    // ── 42: list empty → 200 [] ───────────────────────────────────────────────
    #[tokio::test]
    async fn test_handler_list_tasks_empty() {
        let app = build_router(AppState::new());
        let resp = app
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri("/tasks")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), axum::http::StatusCode::OK);
        let bytes = body_bytes(resp).await;
        let list: Vec<Task> = serde_json::from_slice(&bytes).unwrap();
        assert!(list.is_empty());
    }

    // ── 43: list after creates → 200 [3 tasks] ───────────────────────────────
    #[tokio::test]
    async fn test_handler_list_tasks_after_creates() {
        let state = AppState::new();
        for i in 0..3 {
            state
                .create_task(crate::models::CreateTask {
                    title: format!("Task {i}"),
                })
                .await
                .unwrap();
        }
        let app = build_router(state);
        let resp = app
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri("/tasks")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), axum::http::StatusCode::OK);
        let bytes = body_bytes(resp).await;
        let list: Vec<Task> = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(list.len(), 3);
    }

    // ── update task success → 200 ─────────────────────────────────────────────
    #[tokio::test]
    async fn test_handler_update_task_success() {
        let state = AppState::new();
        let task = state
            .create_task(crate::models::CreateTask {
                title: "Original".into(),
            })
            .await
            .unwrap();
        let app = build_router(state);
        let resp = app
            .oneshot(json_request(
                "PATCH",
                &format!("/tasks/{}", task.id),
                r#"{"status":"InProgress"}"#,
            ))
            .await
            .unwrap();
        assert_eq!(resp.status(), axum::http::StatusCode::OK);
        let bytes = body_bytes(resp).await;
        let updated: Task = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(updated.status, crate::models::TaskStatus::InProgress);
    }

    // ── delete task success → 204 ─────────────────────────────────────────────
    #[tokio::test]
    async fn test_handler_delete_task_success() {
        let state = AppState::new();
        let task = state
            .create_task(crate::models::CreateTask {
                title: "Delete me".into(),
            })
            .await
            .unwrap();
        let app = build_router(state);
        let resp = app
            .oneshot(
                Request::builder()
                    .method("DELETE")
                    .uri(&format!("/tasks/{}", task.id))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), axum::http::StatusCode::NO_CONTENT);
    }
}