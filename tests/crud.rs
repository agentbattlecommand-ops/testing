//! Integration tests for full CRUD operations on /todos

use axum::{
    body::to_bytes,
    http::{Request, StatusCode, header::CONTENT_TYPE},
};
use serde_json::{json, Value};
use tower::ServiceExt;

mod common;

async fn response_json(resp: axum::response::Response) -> Value {
    let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn test_create_todo_returns_201() {
    let (app, _pool) = common::setup_test_app().await;

    let body = json!({ "title": "Buy groceries", "description": "Milk and eggs" });

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/todos")
                .header(CONTENT_TYPE, "application/json")
                .header(axum::http::header::AUTHORIZATION, common::valid_auth_header())
                .body(axum::body::Body::from(body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::CREATED);
    let json = response_json(response).await;
    assert_eq!(json["title"], "Buy groceries");
    assert_eq!(json["completed"], false);
    assert!(json["id"].as_str().is_some());
}

#[tokio::test]
async fn test_list_todos_empty_returns_200() {
    let (app, _pool) = common::setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/todos")
                .header(axum::http::header::AUTHORIZATION, common::valid_auth_header())
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let json = response_json(response).await;
    assert!(json.as_array().unwrap().is_empty());
}

#[tokio::test]
async fn test_list_todos_with_items() {
    let (app, pool) = common::setup_test_app().await;

    // Insert directly via db
    for i in 0..2 {
        todo_rest_api::db::create_todo(
            &pool,
            todo_rest_api::CreateTodo {
                title: format!("Todo {}", i),
                description: None,
            },
        )
        .await
        .unwrap();
    }

    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/todos")
                .header(axum::http::header::AUTHORIZATION, common::valid_auth_header())
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let json = response_json(response).await;
    assert_eq!(json.as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn test_get_todo_returns_200() {
    let (app, pool) = common::setup_test_app().await;

    let todo = todo_rest_api::db::create_todo(
        &pool,
        todo_rest_api::CreateTodo {
            title: "Find me".to_string(),
            description: None,
        },
    )
    .await
    .unwrap();

    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri(format!("/todos/{}", todo.id))
                .header(axum::http::header::AUTHORIZATION, common::valid_auth_header())
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let json = response_json(response).await;
    assert_eq!(json["id"], todo.id.to_string());
}

#[tokio::test]
async fn test_get_todo_not_found_returns_404() {
    let (app, _pool) = common::setup_test_app().await;

    let random_id = uuid::Uuid::new_v4();

    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri(format!("/todos/{}", random_id))
                .header(axum::http::header::AUTHORIZATION, common::valid_auth_header())
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let json = response_json(response).await;
    assert_eq!(json["error"], "Todo not found");
}

#[tokio::test]
async fn test_update_todo_returns_200() {
    let (app, pool) = common::setup_test_app().await;

    let todo = todo_rest_api::db::create_todo(
        &pool,
        todo_rest_api::CreateTodo {
            title: "Old title".to_string(),
            description: None,
        },
    )
    .await
    .unwrap();

    let body = json!({ "title": "New title", "completed": true });

    let response = app
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri(format!("/todos/{}", todo.id))
                .header(CONTENT_TYPE, "application/json")
                .header(axum::http::header::AUTHORIZATION, common::valid_auth_header())
                .body(axum::body::Body::from(body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    let json = response_json(response).await;
    assert_eq!(json["title"], "New title");
    assert_eq!(json["completed"], true);
}

#[tokio::test]
async fn test_delete_todo_returns_204() {
    let (app, pool) = common::setup_test_app().await;

    let todo = todo_rest_api::db::create_todo(
        &pool,
        todo_rest_api::CreateTodo {
            title: "Delete me".to_string(),
            description: None,
        },
    )
    .await
    .unwrap();

    let response = app
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri(format!("/todos/{}", todo.id))
                .header(axum::http::header::AUTHORIZATION, common::valid_auth_header())
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NO_CONTENT);
}