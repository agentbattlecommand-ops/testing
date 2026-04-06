//! Integration tests for consistent error response shapes.

use axum::{
    body::to_bytes,
    http::{Request, StatusCode, header::CONTENT_TYPE},
};
use serde_json::Value;
use tower::ServiceExt;

mod common;

async fn response_json(resp: axum::response::Response) -> Value {
    let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn test_not_found_error_shape() {
    let (app, _pool) = common::setup_test_app().await;
    let random_id = uuid::Uuid::new_v4();

    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri(format!("/todos/{}", random_id))
                .header(
                    axum::http::header::AUTHORIZATION,
                    common::valid_auth_header(),
                )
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
async fn test_auth_error_shape() {
    let (app, _pool) = common::setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/todos")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    let json = response_json(response).await;
    assert!(json["error"].as_str().is_some());
    assert!(!json["error"].as_str().unwrap().is_empty());
}

#[tokio::test]
async fn test_empty_title_returns_400() {
    let (app, _pool) = common::setup_test_app().await;

    let body = serde_json::json!({ "title": "" }).to_string();

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/todos")
                .header(CONTENT_TYPE, "application/json")
                .header(
                    axum::http::header::AUTHORIZATION,
                    common::valid_auth_header(),
                )
                .body(axum::body::Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    let json = response_json(response).await;
    assert_eq!(json["error"], "Title is required");
}

#[tokio::test]
async fn test_error_responses_have_json_content_type() {
    let (app, _pool) = common::setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/todos")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    let ct = response
        .headers()
        .get("content-type")
        .unwrap()
        .to_str()
        .unwrap();
    assert!(ct.contains("application/json"));
}

#[tokio::test]
async fn test_update_nonexistent_todo_returns_404() {
    let (app, _pool) = common::setup_test_app().await;
    let random_id = uuid::Uuid::new_v4();
    let body = serde_json::json!({ "title": "New" }).to_string();

    let response = app
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri(format!("/todos/{}", random_id))
                .header(CONTENT_TYPE, "application/json")
                .header(
                    axum::http::header::AUTHORIZATION,
                    common::valid_auth_header(),
                )
                .body(axum::body::Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let json = response_json(response).await;
    assert_eq!(json["error"], "Todo not found");
}

#[tokio::test]
async fn test_delete_nonexistent_todo_returns_404() {
    let (app, _pool) = common::setup_test_app().await;
    let random_id = uuid::Uuid::new_v4();

    let response = app
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri(format!("/todos/{}", random_id))
                .header(
                    axum::http::header::AUTHORIZATION,
                    common::valid_auth_header(),
                )
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}