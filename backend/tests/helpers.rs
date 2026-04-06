//! Test helpers — spawn a full Axum server against a real PostgreSQL test database.

use axum::{
    middleware,
    routing::{delete, get, post},
    Router,
};
use serde_json::{json, Value};
use sqlx::{postgres::PgPoolOptions, PgPool};
use std::net::SocketAddr;
use tokio::net::TcpListener;
use uuid::Uuid;

use saasforge::{
    auth::{login_handler, me_handler, register_handler, switch_tenant_handler},
    billing::{billing_webhook, get_subscription},
    config::Config,
    middleware::{auth_middleware, tenant_middleware},
    project::{create_project, delete_project, get_project, list_projects},
    state::AppState,
    tenant::{create_tenant_handler, get_tenant_handler, list_tenants_handler},
};

/// A running test server instance.
pub struct TestApp {
    pub addr: SocketAddr,
    pub pool: PgPool,
    /// reqwest client with cookie store enabled.
    pub client: reqwest::Client,
    /// Base URL, e.g. `http://127.0.0.1:12345/api/v1`.
    pub api_base: String,
}

impl TestApp {
    /// Register a new user and immediately log in, storing the cookie.
    /// Returns `(user_id, email)`.
    pub async fn register_and_login(&self, email: &str, password: &str) -> (Uuid, String) {
        // Register
        let resp = self
            .client
            .post(format!("{}/auth/register", self.api_base))
            .json(&json!({
                "email": email,
                "password": password,
                "name": "Test User"
            }))
            .send()
            .await
            .expect("register failed");

        let body: Value = resp.json().await.expect("register body");
        let user_id = Uuid::parse_str(body["id"].as_str().unwrap()).unwrap();

        // Login
        self.client
            .post(format!("{}/auth/login", self.api_base))
            .json(&json!({
                "email": email,
                "password": password
            }))
            .send()
            .await
            .expect("login failed");

        (user_id, email.to_string())
    }

    /// Create an organisation (requires being logged in).
    pub async fn create_org(&self, name: &str) -> Uuid {
        let resp = self
            .client
            .post(format!("{}/organizations", self.api_base))
            .json(&json!({ "name": name }))
            .send()
            .await
            .expect("create org failed");

        let body: Value = resp.json().await.expect("org body");
        Uuid::parse_str(body["id"].as_str().unwrap()).unwrap()
    }

    /// Switch the active tenant (updates the session cookie).
    pub async fn switch_tenant(&self, tenant_id: Uuid) {
        self.client
            .post(format!("{}/auth/switch-tenant", self.api_base))
            .json(&json!({ "tenant_id": tenant_id }))
            .send()
            .await
            .expect("switch tenant failed");
    }
}

/// Spin up a test Axum server, run migrations, and return a `TestApp`.
pub async fn spawn_app() -> TestApp {
    let database_url = std::env::var("TEST_DATABASE_URL")
        .or_else(|_| std::env::var("DATABASE_URL"))
        .unwrap_or_else(|_| "postgres://postgres:postgres@localhost/saasforge_test".to_string());

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to connect to test database");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Migrations failed");

    let config = Config {
        database_url,
        jwt_secret: "test_secret_key_at_least_32_bytes!!".to_string(),
        cookie_domain: "localhost".to_string(),
        jwt_expiry_secs: 3600,
        bind_addr: "127.0.0.1:0".to_string(),
    };

    let state = AppState::new(pool.clone(), config);

    // Build the same router as main.rs
    let public_routes = Router::new()
        .route("/auth/register", post(register_handler))
        .route("/auth/login", post(login_handler))
        .route("/billing/webhook", post(billing_webhook));

    let auth_only_routes = Router::new()
        .route("/auth/me", get(me_handler))
        .route("/auth/switch-tenant", post(switch_tenant_handler))
        .route("/organizations", post(create_tenant_handler))
        .route("/organizations", get(list_tenants_handler))
        .route("/organizations/:id", get(get_tenant_handler))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ));

    let tenant_routes = Router::new()
        .route("/projects", post(create_project))
        .route("/projects", get(list_projects))
        .route("/projects/:id", get(get_project))
        .route("/projects/:id", delete(delete_project))
        .route("/billing/subscription", get(get_subscription))
        .layer(middleware::from_fn(tenant_middleware))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ));

    let api_v1 = Router::new()
        .merge(public_routes)
        .merge(auth_only_routes)
        .merge(tenant_routes);

    let app = Router::new()
        .nest("/api/v1", api_v1)
        .with_state(state);

    let listener = TcpListener::bind("127.0.0.1:0")
        .await
        .expect("Failed to bind test port");
    let addr = listener.local_addr().expect("Failed to get local addr");

    tokio::spawn(async move {
        axum::serve(listener, app).await.expect("Server error");
    });

    let client = reqwest::Client::builder()
        .cookie_store(true)
        .build()
        .expect("Failed to build reqwest client");

    TestApp {
        addr,
        pool,
        client,
        api_base: format!("http://{addr}/api/v1"),
    }
}