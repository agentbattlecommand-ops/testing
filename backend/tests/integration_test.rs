//! Integration tests for SaaS Forge.
//!
//! These tests require a running PostgreSQL instance. Set `TEST_DATABASE_URL`
//! or `DATABASE_URL` in the environment before running.
//!
//! Run with: `cargo test --test integration_test`

mod helpers;

use helpers::{spawn_app, TestApp};
use serde_json::{json, Value};
use uuid::Uuid;

// ─────────────────────── I01: Registration and Login ───────────────────────

#[tokio::test]
#[ignore = "requires postgres"]
async fn test_full_registration_and_login_flow() {
    let app = spawn_app().await;

    // Step 1: Register
    let register_body = json!({
        "email": "newuser@test.com",
        "password": "SecurePass123!",
        "name": "Test User"
    });

    let resp = app
        .client
        .post(format!("{}/auth/register", app.api_base))
        .json(&register_body)
        .send()
        .await
        .expect("register request failed");

    assert_eq!(resp.status().as_u16(), 200, "register should return 200");

    let body: Value = resp.json().await.expect("register body should be JSON");
    assert!(body["id"].is_string(), "response should contain id");
    assert_eq!(body["email"], "newuser@test.com");
    assert_eq!(body["name"], "Test User");
    assert!(body.get("password").is_none(), "must not expose password");
    assert!(
        body.get("password_hash").is_none(),
        "must not expose password_hash"
    );

    // Step 2: Login
    let login_body = json!({
        "email": "newuser@test.com",
        "password": "SecurePass123!"
    });

    let resp = app
        .client
        .post(format!("{}/auth/login", app.api_base))
        .json(&login_body)
        .send()
        .await
        .expect("login request failed");

    assert_eq!(resp.status().as_u16(), 200, "login should return 200");

    // Check Set-Cookie header
    let set_cookie = resp
        .headers()
        .get("set-cookie")
        .expect("Set-Cookie header must be present")
        .to_str()
        .expect("Set-Cookie must be valid string");

    assert!(
        set_cookie.contains("__session="),
        "cookie must be named __session"
    );
    assert!(
        set_cookie.to_lowercase().contains("httponly"),
        "cookie must be HttpOnly"
    );
    assert!(
        set_cookie.to_lowercase().contains("samesite"),
        "cookie must have SameSite"
    );

    // Step 3: GET /auth/me
    let resp = app
        .client
        .get(format!("{}/auth/me", app.api_base))
        .send()
        .await
        .expect("me request failed");

    assert_eq!(resp.status().as_u16(), 200, "/me should return 200");

    let me: Value = resp.json().await.expect("me body should be JSON");
    assert_eq!(me["email"], "newuser@test.com");
}

// ─────────────────────── I02: Organisation creation ───────────────────────

#[tokio::test]
#[ignore = "requires postgres"]
async fn test_organization_creation_and_tenant_scoping() {
    let app = spawn_app().await;
    let (user_id, _) = app.register_and_login("orguser@test.com", "SecurePass123!").await;

    // Create org
    let resp = app
        .client
        .post(format!("{}/organizations", app.api_base))
        .json(&json!({ "name": "Acme Corp" }))
        .send()
        .await
        .expect("create org request failed");

    assert_eq!(resp.status().as_u16(), 201, "create org should return 201");

    let org: Value = resp.json().await.expect("org body should be JSON");
    assert!(org["id"].is_string(), "org should have an id");
    assert_eq!(org["name"], "Acme Corp");
    assert_eq!(org["owner_id"], user_id.to_string());

    let org_id = Uuid::parse_str(org["id"].as_str().unwrap()).expect("org id must be valid UUID");

    // Switch tenant
    let resp = app
        .client
        .post(format!("{}/auth/switch-tenant", app.api_base))
        .json(&json!({ "tenant_id": org_id }))
        .send()
        .await
        .expect("switch tenant request failed");

    assert_eq!(resp.status().as_u16(), 200, "switch tenant should return 200");

    let set_cookie = resp
        .headers()
        .get("set-cookie")
        .expect("new Set-Cookie must be present")
        .to_str()
        .unwrap();

    assert!(set_cookie.contains("__session="), "new cookie must be __session");
}

// ─────────────────────── I03: Project CRUD with tenant isolation ───────────────────────

#[tokio::test]
#[ignore = "requires postgres"]
async fn test_project_crud_tenant_isolated() {
    let app = spawn_app().await;

    // User A: create account, org, switch tenant
    let _ = app
        .register_and_login("user_a@test.com", "SecurePass123!")
        .await;
    let org_a = app.create_org("Org A").await;
    app.switch_tenant(org_a).await;

    // Create project as User A
    let resp = app
        .client
        .post(format!("{}/projects", app.api_base))
        .json(&json!({ "name": "Project Alpha" }))
        .send()
        .await
        .expect("create project failed");

    assert_eq!(resp.status().as_u16(), 201, "create project should return 201");
    let proj: Value = resp.json().await.unwrap();
    assert_eq!(proj["name"], "Project Alpha");
    assert_eq!(proj["tenant_id"], org_a.to_string());

    // List projects for User A — should see Project Alpha
    let resp = app
        .client
        .get(format!("{}/projects", app.api_base))
        .send()
        .await
        .expect("list projects failed");

    assert_eq!(resp.status().as_u16(), 200);
    let projects: Vec<Value> = resp.json().await.unwrap();
    assert_eq!(projects.len(), 1);
    assert_eq!(projects[0]["name"], "Project Alpha");

    // Spawn a second client for User B
    let app_b = spawn_app().await;
    app_b
        .register_and_login("user_b@test.com", "SecurePass123!")
        .await;
    let org_b = app_b.create_org("Org B").await;
    app_b.switch_tenant(org_b).await;

    // User B should see NO projects
    let resp = app_b
        .client
        .get(format!("{}/projects", app_b.api_base))
        .send()
        .await
        .expect("list projects (user B) failed");

    assert_eq!(resp.status().as_u16(), 200);
    let projects_b: Vec<Value> = resp.json().await.unwrap();
    assert_eq!(
        projects_b.len(),
        0,
        "User B must not see User A's projects (tenant isolation)"
    );
}

// ─────────────────────── Additional edge-case integration tests ───────────────────────

#[tokio::test]
#[ignore = "requires postgres"]
async fn test_missing_cookie_returns_401() {
    let app = spawn_app().await;

    // Fresh client with no cookies
    let client = reqwest::Client::builder()
        .cookie_store(false)
        .build()
        .unwrap();

    let resp = client
        .get(format!("{}/auth/me", app.api_base))
        .send()
        .await
        .expect("request failed");

    assert_eq!(resp.status().as_u16(), 401);
}

#[tokio::test]
#[ignore = "requires postgres"]
async fn test_invalid_cookie_returns_401() {
    let app = spawn_app().await;

    let client = reqwest::Client::builder()
        .cookie_store(false)
        .build()
        .unwrap();

    let resp = client
        .get(format!("{}/auth/me", app.api_base))
        .header("Cookie", "__session=not.a.valid.token")
        .send()
        .await
        .expect("request failed");

    assert_eq!(resp.status().as_u16(), 401);
}

#[tokio::test]
#[ignore = "requires postgres"]
async fn test_duplicate_email_registration_returns_400() {
    let app = spawn_app().await;
    let email = format!("dup_{}@test.com", Uuid::new_v4());

    // First registration
    app.client
        .post(format!("{}/auth/register", app.api_base))
        .json(&json!({
            "email": email,
            "password": "SecurePass123!",
            "name": "First"
        }))
        .send()
        .await
        .unwrap();

    // Duplicate registration
    let resp = app
        .client
        .post(format!("{}/auth/register", app.api_base))
        .json(&json!({
            "email": email,
            "password": "AnotherPass456!",
            "name": "Second"
        }))
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status().as_u16(), 400, "duplicate email must return 400");
    let body: Value = resp.json().await.unwrap();
    let error_msg = body["error"].as_str().unwrap_or("");
    assert!(
        error_msg.to_lowercase().contains("email"),
        "error must mention email, got: {error_msg}"
    );
}

#[tokio::test]
#[ignore = "requires postgres"]
async fn test_wrong_password_returns_401() {
    let app = spawn_app().await;
    let email = format!("wrongpwd_{}@test.com", Uuid::new_v4());

    app.client
        .post(format!("{}/auth/register", app.api_base))
        .json(&json!({
            "email": email,
            "password": "CorrectPass123!",
            "name": "User"
        }))
        .send()
        .await
        .unwrap();

    let resp = app
        .client
        .post(format!("{}/auth/login", app.api_base))
        .json(&json!({
            "email": email,
            "password": "WrongPass456!"
        }))
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status().as_u16(), 401);
}

#[tokio::test]
#[ignore = "requires postgres"]
async fn test_create_project_without_tenant_returns_403() {
    let app = spawn_app().await;
    // Login without switching tenant => JWT has tenant_id = None
    app.register_and_login("notenant@test.com", "SecurePass123!")
        .await;

    let resp = app
        .client
        .post(format!("{}/projects", app.api_base))
        .json(&json!({ "name": "Should Fail" }))
        .send()
        .await
        .unwrap();

    // tenant_middleware should reject with 403
    assert_eq!(resp.status().as_u16(), 403);
}

#[tokio::test]
#[ignore = "requires postgres"]
async fn test_get_nonexistent_project_returns_404() {
    let app = spawn_app().await;
    app.register_and_login("proj404@test.com", "SecurePass123!")
        .await;
    let org = app.create_org("Org 404").await;
    app.switch_tenant(org).await;

    let random_id = Uuid::new_v4();
    let resp = app
        .client
        .get(format!("{}/projects/{random_id}", app.api_base))
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status().as_u16(), 404);
}

#[tokio::test]
#[ignore = "requires postgres"]
async fn test_billing_subscription_stub() {
    let app = spawn_app().await;
    app.register_and_login("billing@test.com", "SecurePass123!")
        .await;
    let org = app.create_org("Billing Corp").await;
    app.switch_tenant(org).await;

    let resp = app
        .client
        .get(format!("{}/billing/subscription", app.api_base))
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status().as_u16(), 200);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["plan"], "free");
    assert_eq!(body["status"], "active");
}

#[tokio::test]
#[ignore = "requires postgres"]
async fn test_billing_webhook_stub() {
    let app = spawn_app().await;

    let client = reqwest::Client::new();
    let resp = client
        .post(format!("{}/billing/webhook", app.api_base))
        .body(r#"{"type":"payment.succeeded"}"#)
        .header("content-type", "application/json")
        .send()
        .await
        .unwrap();

    assert_eq!(resp.status().as_u16(), 200);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["received"], true);
}