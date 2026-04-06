//! Integration test suite for todo-rest-api.
//!
//! Each sub-module covers a different functional area.

mod common;

// ─── Health endpoint ──────────────────────────────────────────────────────────

mod health {
    use super::common;
    use axum::{
        body::to_bytes,
        http::{Request, StatusCode},
    };
    use tower::ServiceExt;

    #[tokio::test]
    async fn test_health_check_returns_200() {
        let (app, _pool) = common::setup_test_app().await;
        let response = app
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri("/health")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn test_health_check_body_contains_status_healthy() {
        let (app, _pool) = common::setup_test_app().await;
        let response = app
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri("/health")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let json: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(json["status"], "healthy");
    }

    #[tokio::test]
    async fn test_health_check_no_auth_required() {
        let (app, _pool) = common::setup_test_app().await;
        let response = app
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri("/health")
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
    }
}

// ─── CRUD ─────────────────────────────────────────────────────────────────────

mod crud {
    use super::common;
    use axum::{
        body::to_bytes,
        http::{header::CONTENT_TYPE, Request, StatusCode},
    };
    use serde_json::{json, Value};
    use tower::ServiceExt;

    async fn body_json(resp: axum::response::Response) -> Value {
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
                    .header(
                        axum::http::header::AUTHORIZATION,
                        common::valid_auth_header(),
                    )
                    .body(axum::body::Body::from(body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::CREATED);
        let json = body_json(response).await;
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
                    .header(
                        axum::http::header::AUTHORIZATION,
                        common::valid_auth_header(),
                    )
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        let json = body_json(response).await;
        assert!(json.as_array().unwrap().is_empty());
    }

    #[tokio::test]
    async fn test_list_todos_with_items() {
        let (app, pool) = common::setup_test_app().await;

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
                    .header(
                        axum::http::header::AUTHORIZATION,
                        common::valid_auth_header(),
                    )
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        let json = body_json(response).await;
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
                    .header(
                        axum::http::header::AUTHORIZATION,
                        common::valid_auth_header(),
                    )
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        let json = body_json(response).await;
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
        let json = body_json(response).await;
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
                    .header(
                        axum::http::header::AUTHORIZATION,
                        common::valid_auth_header(),
                    )
                    .body(axum::body::Body::from(body.to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
        let json = body_json(response).await;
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
                    .header(
                        axum::http::header::AUTHORIZATION,
                        common::valid_auth_header(),
                    )
                    .body(axum::body::Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::NO_CONTENT);
    }
}

// ─── Auth ─────────────────────────────────────────────────────────────────────

mod auth_tests {
    use super::common;
    use axum::{
        body::to_bytes,
        http::{Request, StatusCode},
    };
    use serde_json::Value;
    use tower::ServiceExt;

    async fn body_json(resp: axum::response::Response) -> Value {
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
        let json = body_json(response).await;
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
    async fn test_valid_auth_on_post_todos() {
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
}

// ─── Error response shapes ────────────────────────────────────────────────────

mod error_responses {
    use super::common;
    use axum::{
        body::to_bytes,
        http::{header::CONTENT_TYPE, Request, StatusCode},
    };
    use serde_json::Value;
    use tower::ServiceExt;

    async fn body_json(resp: axum::response::Response) -> Value {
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
        let json = body_json(response).await;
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
        let json = body_json(response).await;
        let msg = json["error"].as_str().unwrap();
        assert!(!msg.is_empty());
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
        let json = body_json(response).await;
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
        let json = body_json(response).await;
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
}