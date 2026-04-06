//! Integration tests covering the full request–broadcast path.
//!
//! These tests exercise the REST handlers and WebSocket broadcast loop
//! end-to-end using `tower::ServiceExt::oneshot` for HTTP calls and a
//! direct `AppState::subscribe()` handle for the broadcast path (avoiding
//! the need to spin up a real TCP listener).

use axum::{body::Body, http::Request};
use http_body_util::BodyExt;
use realtime_task_api::{
    build_router,
    models::{CreateTask, Task, TaskEvent, TaskStatus, UpdateTask},
    store::AppState,
    AppError,
};
use tower::ServiceExt;
use uuid::Uuid;

// ─── Helpers ─────────────────────────────────────────────────────────────────

fn json_post(uri: &str, body: &str) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap()
}

fn json_patch(uri: &str, body: &str) -> Request<Body> {
    Request::builder()
        .method("PATCH")
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(body.to_string()))
        .unwrap()
}

fn delete_req(uri: &str) -> Request<Body> {
    Request::builder()
        .method("DELETE")
        .uri(uri)
        .body(Body::empty())
        .unwrap()
}

fn get_req(uri: &str) -> Request<Body> {
    Request::builder()
        .method("GET")
        .uri(uri)
        .body(Body::empty())
        .unwrap()
}

async fn body_bytes(resp: axum::response::Response) -> bytes::Bytes {
    resp.into_body().collect().await.unwrap().to_bytes()
}

// ─── REST happy-path tests ────────────────────────────────────────────────────

/// POST /tasks with valid payload → 201 + Task JSON
#[tokio::test]
async fn integration_create_task_returns_201() {
    let app = build_router(AppState::new());
    let resp = app
        .oneshot(json_post("/tasks", r#"{"title":"Buy milk"}"#))
        .await
        .unwrap();
    assert_eq!(resp.status(), axum::http::StatusCode::CREATED);
    let bytes = body_bytes(resp).await;
    let task: Task = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(task.title, "Buy milk");
    assert_eq!(task.status, TaskStatus::Pending);
    assert!(!task.id.is_nil());
}

/// GET /tasks on empty store → 200 + []
#[tokio::test]
async fn integration_list_tasks_empty() {
    let app = build_router(AppState::new());
    let resp = app.oneshot(get_req("/tasks")).await.unwrap();
    assert_eq!(resp.status(), axum::http::StatusCode::OK);
    let bytes = body_bytes(resp).await;
    let list: Vec<Task> = serde_json::from_slice(&bytes).unwrap();
    assert!(list.is_empty());
}

/// Create + list → list contains the new task
#[tokio::test]
async fn integration_list_tasks_after_create() {
    let state = AppState::new();
    state
        .create_task(CreateTask { title: "Item A".into() })
        .await
        .unwrap();
    let app = build_router(state);
    let resp = app.oneshot(get_req("/tasks")).await.unwrap();
    assert_eq!(resp.status(), axum::http::StatusCode::OK);
    let bytes = body_bytes(resp).await;
    let list: Vec<Task> = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].title, "Item A");
}

/// PATCH existing task → 200 + updated task
#[tokio::test]
async fn integration_update_task_success() {
    let state = AppState::new();
    let task = state
        .create_task(CreateTask { title: "Old title".into() })
        .await
        .unwrap();
    let app = build_router(state);
    let resp = app
        .oneshot(json_patch(
            &format!("/tasks/{}", task.id),
            r#"{"status":"InProgress"}"#,
        ))
        .await
        .unwrap();
    assert_eq!(resp.status(), axum::http::StatusCode::OK);
    let bytes = body_bytes(resp).await;
    let updated: Task = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(updated.id, task.id);
    assert_eq!(updated.status, TaskStatus::InProgress);
}

/// DELETE existing task → 204
#[tokio::test]
async fn integration_delete_task_success() {
    let state = AppState::new();
    let task = state
        .create_task(CreateTask { title: "Bye".into() })
        .await
        .unwrap();
    let app = build_router(state.clone());
    let resp = app
        .oneshot(delete_req(&format!("/tasks/{}", task.id)))
        .await
        .unwrap();
    assert_eq!(resp.status(), axum::http::StatusCode::NO_CONTENT);
    assert!(state.list_tasks().await.is_empty());
}

// ─── REST error-path tests ────────────────────────────────────────────────────

/// POST with empty title → 400
#[tokio::test]
async fn integration_create_empty_title_returns_400() {
    let app = build_router(AppState::new());
    let resp = app
        .oneshot(json_post("/tasks", r#"{"title":""}"#))
        .await
        .unwrap();
    assert_eq!(resp.status(), axum::http::StatusCode::BAD_REQUEST);
}

/// PATCH non-existent UUID → 404
#[tokio::test]
async fn integration_update_nonexistent_returns_404() {
    let app = build_router(AppState::new());
    let resp = app
        .oneshot(json_patch(
            "/tasks/00000000-0000-0000-0000-000000000001",
            r#"{"title":"X"}"#,
        ))
        .await
        .unwrap();
    assert_eq!(resp.status(), axum::http::StatusCode::NOT_FOUND);
}

/// DELETE non-existent UUID → 404
#[tokio::test]
async fn integration_delete_nonexistent_returns_404() {
    let app = build_router(AppState::new());
    let resp = app
        .oneshot(delete_req(
            "/tasks/00000000-0000-0000-0000-000000000001",
        ))
        .await
        .unwrap();
    assert_eq!(resp.status(), axum::http::StatusCode::NOT_FOUND);
}

/// PATCH with invalid UUID segment → 400
#[tokio::test]
async fn integration_patch_invalid_uuid_returns_400() {
    let app = build_router(AppState::new());
    let resp = app
        .oneshot(json_patch("/tasks/not-a-uuid", r#"{"title":"X"}"#))
        .await
        .unwrap();
    assert_eq!(resp.status(), axum::http::StatusCode::BAD_REQUEST);
}

/// Malformed JSON body → 400
#[tokio::test]
async fn integration_malformed_json_returns_400() {
    let app = build_router(AppState::new());
    let resp = app
        .oneshot(json_post("/tasks", "{bad json!!!}"))
        .await
        .unwrap();
    assert_eq!(resp.status(), axum::http::StatusCode::BAD_REQUEST);
}

// ─── Broadcast path tests ─────────────────────────────────────────────────────

/// CREATE via store → broadcast receiver gets task_created event
#[tokio::test]
async fn integration_create_broadcasts_task_created() {
    let state = AppState::new();
    let mut rx = state.subscribe();
    state
        .create_task(CreateTask { title: "Broadcast".into() })
        .await
        .unwrap();
    let event: TaskEvent = rx.recv().await.unwrap();
    assert_eq!(event.event, "task_created");
    assert!(event.task.is_some());
    assert_eq!(event.task.unwrap().title, "Broadcast");
    assert!(event.task_id.is_none());
}

/// UPDATE via store → broadcast receiver gets task_updated event
#[tokio::test]
async fn integration_update_broadcasts_task_updated() {
    let state = AppState::new();
    let task = state
        .create_task(CreateTask { title: "Updatable".into() })
        .await
        .unwrap();
    let mut rx = state.subscribe();
    state
        .update_task(
            task.id,
            UpdateTask {
                status: Some(TaskStatus::Completed),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    let event: TaskEvent = rx.recv().await.unwrap();
    assert_eq!(event.event, "task_updated");
    assert_eq!(event.task.unwrap().status, TaskStatus::Completed);
}

/// DELETE via store → broadcast receiver gets task_deleted event with task_id
#[tokio::test]
async fn integration_delete_broadcasts_task_deleted() {
    let state = AppState::new();
    let task = state
        .create_task(CreateTask { title: "Deletable".into() })
        .await
        .unwrap();
    let id = task.id;
    let mut rx = state.subscribe();
    state.delete_task(id).await.unwrap();
    let event: TaskEvent = rx.recv().await.unwrap();
    assert_eq!(event.event, "task_deleted");
    assert!(event.task.is_none());
    assert_eq!(event.task_id, Some(id));
}

/// Fan-out: 3 concurrent receivers all get the same event
#[tokio::test]
async fn integration_fan_out_three_receivers() {
    let state = AppState::new();
    let mut rx1 = state.subscribe();
    let mut rx2 = state.subscribe();
    let mut rx3 = state.subscribe();

    state
        .create_task(CreateTask { title: "Fan-out".into() })
        .await
        .unwrap();

    let e1 = rx1.recv().await.unwrap();
    let e2 = rx2.recv().await.unwrap();
    let e3 = rx3.recv().await.unwrap();

    assert_eq!(e1.event, "task_created");
    assert_eq!(e2.event, "task_created");
    assert_eq!(e3.event, "task_created");

    let id1 = e1.task.as_ref().unwrap().id;
    let id2 = e2.task.as_ref().unwrap().id;
    let id3 = e3.task.as_ref().unwrap().id;
    assert_eq!(id1, id2);
    assert_eq!(id2, id3);
}

/// No receivers → create does not panic and returns the task
#[tokio::test]
async fn integration_no_receivers_no_panic() {
    let state = AppState::new();
    let result = state
        .create_task(CreateTask { title: "Silent".into() })
        .await;
    assert!(result.is_ok());
}

/// Lagged receiver: fill channel beyond capacity, then drain — no panic
#[tokio::test]
async fn integration_lagged_receiver_no_panic() {
    // Create a fresh state with a very small effective channel.
    // We use the real capacity (100) but simply send > 100 events without reading.
    let state = AppState::new();
    // Create a subscriber but don't read from it — it will lag.
    let mut rx = state.subscribe();

    // Send 110 events (more than the channel capacity of 100).
    for i in 0..110u32 {
        let _ = state
            .create_task(CreateTask { title: format!("Task {i}") })
            .await;
    }

    // The receiver should get a Lagged error, which we handle gracefully.
    let mut received = 0usize;
    let mut lagged = false;
    loop {
        match rx.recv().await {
            Ok(_) => {
                received += 1;
                if received >= 10 {
                    break;
                }
            }
            Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {
                lagged = true;
                // Continue draining after lag.
            }
            Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
        }
    }
    assert!(lagged, "Expected lagged error for slow receiver");
}

/// Concurrent creates produce unique IDs and are all stored
#[tokio::test]
async fn integration_concurrent_creates_unique_ids() {
    use futures::future::join_all;

    let state = AppState::new();
    let handles: Vec<_> = (0..20)
        .map(|i| {
            let s = state.clone();
            tokio::spawn(async move {
                s.create_task(CreateTask { title: format!("Concurrent {i}") })
                    .await
                    .unwrap()
            })
        })
        .collect();

    let tasks: Vec<Task> = join_all(handles)
        .await
        .into_iter()
        .map(|r| r.unwrap())
        .collect();

    assert_eq!(tasks.len(), 20);
    let ids: std::collections::HashSet<_> = tasks.iter().map(|t| t.id).collect();
    assert_eq!(ids.len(), 20);
    assert_eq!(state.list_tasks().await.len(), 20);
}

/// AppError::TaskNotFound carries the correct UUID
#[tokio::test]
async fn integration_app_error_task_not_found_carries_uuid() {
    let state = AppState::new();
    let random = Uuid::new_v4();
    let result = state
        .update_task(random, UpdateTask::default())
        .await;
    match result {
        Err(AppError::TaskNotFound(id)) => assert_eq!(id, random),
        other => panic!("Expected TaskNotFound, got {other:?}"),
    }
}

/// Full cycle: create → update → delete, all events received in order
#[tokio::test]
async fn integration_full_lifecycle_events_in_order() {
    let state = AppState::new();
    let mut rx = state.subscribe();

    let task = state
        .create_task(CreateTask { title: "Lifecycle".into() })
        .await
        .unwrap();

    state
        .update_task(
            task.id,
            UpdateTask {
                status: Some(TaskStatus::InProgress),
                ..Default::default()
            },
        )
        .await
        .unwrap();

    state.delete_task(task.id).await.unwrap();

    let e1 = rx.recv().await.unwrap();
    let e2 = rx.recv().await.unwrap();
    let e3 = rx.recv().await.unwrap();

    assert_eq!(e1.event, "task_created");
    assert_eq!(e2.event, "task_updated");
    assert_eq!(e3.event, "task_deleted");

    assert_eq!(e1.task.as_ref().unwrap().id, task.id);
    assert_eq!(e2.task.as_ref().unwrap().id, task.id);
    assert_eq!(e3.task_id, Some(task.id));
}