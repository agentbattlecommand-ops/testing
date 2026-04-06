//! SaaS Forge — server entry point.
//!
//! Starts the Axum HTTP server, connects to PostgreSQL, runs migrations,
//! and registers all API routes.

use axum::{
    middleware,
    routing::{delete, get, post},
    Router,
};
use sqlx::postgres::PgPoolOptions;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use saasforge::{
    auth::{login_handler, me_handler, register_handler, switch_tenant_handler},
    billing::{billing_webhook, get_subscription},
    config::Config,
    middleware::{auth_middleware, tenant_middleware},
    project::{create_project, delete_project, get_project, list_projects},
    state::AppState,
    tenant::{create_tenant_handler, get_tenant_handler, list_tenants_handler},
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialise tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "saasforge=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = Config::from_env().map_err(|e| anyhow::anyhow!(e.to_string()))?;

    // Connect to PostgreSQL
    let pool = PgPoolOptions::new()
        .max_connections(20)
        .connect(&config.database_url)
        .await
        .map_err(|e| anyhow::anyhow!("Database connection failed: {e}"))?;

    // Run migrations
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .map_err(|e| anyhow::anyhow!("Migration failed: {e}"))?;

    let state = AppState::new(pool, config.clone());

    // ──────────────────────── Router ────────────────────────

    // Public routes (no auth required)
    let public_routes = Router::new()
        .route("/auth/register", post(register_handler))
        .route("/auth/login", post(login_handler))
        .route("/billing/webhook", post(billing_webhook));

    // Authenticated routes (JWT required, no tenant required)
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

    // Tenant-scoped routes (JWT + tenant_id required)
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
        .layer(TraceLayer::new_for_http())
        .layer(
            CorsLayer::new()
                .allow_origin(tower_http::cors::Any)
                .allow_methods(tower_http::cors::Any)
                .allow_headers(tower_http::cors::Any),
        )
        .with_state(state);

    let bind_addr: std::net::SocketAddr = config
        .bind_addr
        .parse()
        .map_err(|e| anyhow::anyhow!("Invalid bind address: {e}"))?;

    tracing::info!("Starting SaaS Forge on {bind_addr}");

    let listener = tokio::net::TcpListener::bind(bind_addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}