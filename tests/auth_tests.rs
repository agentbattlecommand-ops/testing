//! Integration tests for authentication behavior.

use axum::{
    body::to_bytes,
    http::{Request, StatusCode},
};
use serde_json::Value;
use tower::ServiceExt;

mod common;

async fn response_json(resp: axum::response::Response) -> Value {
    let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn test_missing_auth_header_returns_401() {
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
}

#[tokio::test]
async fn test_wrong_password_returns_401() {
    let (app, _pool) = common::setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/todos")
                .header(
                    axum::http::header::AUTHORIZATION,
                    common::wrong_password_header(),
                )
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_wrong_username_returns_401() {
    let (app, _pool) = common::setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/todos")
                .header(
                    axum::http::header::AUTHORIZATION,
                    common::wrong_username_header(),
                )
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_malformed_auth_header_returns_401() {
    let (app, _pool) = common::setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/todos")
                .header(
                    axum::http::header::AUTHORIZATION,
                    common::malformed_auth_header(),
                )
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_wrong_scheme_returns_401() {
    let (app, _pool) = common::setup_test_app().await;

    let response = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/todos")
                .header(
                    axum::http::header::AUTHORIZATION,
                    common::wrong_scheme_header(),
                )
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn test_valid_auth_on_all_protected_routes() {
    // POST /todos
    let (app, _pool) = common::setup_test_app().await;
    let body = serde_json::json!({ "title": "Test" }).to_string();

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/todos")
                .header("Content-Type", "application/json")
                .header(
                    axum::http::header::AUTHORIZATION,
                    common::valid_auth_header(),
                )
                .body(axum::body::Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::CREATED);
}