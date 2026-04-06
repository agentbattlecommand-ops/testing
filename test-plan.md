

# StealthForge SaaS Starter Kit — Complete Test Specification

## Preamble: Test Infrastructure

All backend tests live in `backend/`. Unit tests are `#[cfg(test)] mod tests` inside each source file. Integration tests live in `backend/tests/integration_test.rs`. All integration tests require a running PostgreSQL instance (test database). The test harness must provide a helper to spin up the Axum app via `axum::Router` with a test `PgPool`.

**Shared Test Helpers** (must exist in `backend/tests/helpers.rs` or a `test_helpers` module):

```rust
// Creates a unique test database, runs migrations, returns PgPool + AppState
pub async fn spawn_app() -> TestApp;

pub struct TestApp {
    pub addr: SocketAddr,
    pub pool: PgPool,
    pub client: reqwest::Client, // cookie-storing client
    pub api_base: String,        // e.g., "http://127.0.0.1:{port}/api/v1"
}
```

---

## UNIT TESTS

---

### U01: `test_config_loads_from_env`
**File**: `src/config.rs`
**Setup**: Set env vars `DATABASE_URL="postgres://test:test@localhost/test"`, `JWT_SECRET="supersecretkey123"`, `COOKIE_DOMAIN="localhost"`.
**Action**: Call `Config::from_env()`.
**Assertion**: Returns `Ok(config)` where `config.database_url == "postgres://test:test@localhost/test"`, `config.jwt_secret == "supersecretkey123"`, `config.cookie_domain == "localhost"`.

---

### U02: `test_config_missing_jwt_secret_fails`
**File**: `src/config.rs`
**Setup**: Set `DATABASE_URL` but ensure `JWT_SECRET` is NOT set (remove from env).
**Action**: Call `Config::from_env()`.
**Assertion**: Returns `Err` — the error message must contain `"JWT_SECRET"`.

---

### U03: `test_password_hash_and_verify_roundtrip`
**File**: `src/auth.rs`
**Setup**: `password = "C0mpl3x!Pass#2024"`.
**Action**: Call `hash_password(password)` then `verify_password(password, &hash)`.
**Assertion**: `hash_password` returns `Ok(hash)` where `hash != password`. `verify_password` returns `Ok(true)`.

---

### U04: `test_password_verify_wrong_password_fails`
**File**: `src/auth.rs`
**Setup**: `password = "correct_password"`, `wrong = "wrong_password"`. Hash `password`.
**Action**: Call `verify_password(wrong, &hash)`.
**Assertion**: Returns `Ok(false)` or `Err(AppError::InvalidCredentials)` — password must NOT verify.

---

### U05: `test_password_hash_empty_string`
**File**: `src/auth.rs`
**Setup**: `password = ""`.
**Action**: Call `hash_password(password)`.
**Assertion**: Returns `Err(AppError::Validation(_))` with message containing `"password"` (empty passwords must be rejected at the hash layer or the caller layer — the test enforces that empty strings do not produce valid hashes silently).

---

### U06: `test_jwt_encode_decode_roundtrip`
**File**: `src/auth.rs`
**Setup**: Create `Claims { sub: Uuid::new_v4(), tenant_id: Some(Uuid::new_v4()), exp: (Utc::now() + Duration::hours(1)).timestamp() as usize }`. `secret = "test_secret_key_at_least_32_bytes!!"`.
**Action**: Call `encode_jwt(&claims, secret)` then `decode_jwt(&token, secret)`.
**Assertion**: Decoded claims have identical `sub`, `tenant_id`, and `exp` values.

---

### U07: `test_jwt_decode_expired_token`
**File**: `src/auth.rs`
**Setup**: Create claims with `exp` set to `(Utc::now() - Duration::hours(1)).timestamp() as usize` (already expired). Encode with valid secret.
**Action**: Call `decode_jwt(&token, secret)`.
**Assertion**: Returns `Err(AppError::Unauthorized)` — expired tokens must be rejected.

---

### U08: `test_jwt_decode_wrong_secret`
**File**: `src/auth.rs`
**Setup**: Encode claims with `secret_a = "secret_a_32_bytes_long_enough!!!"`. Decode with `secret_b = "secret_b_32_bytes_long_enough!!!"`.
**Action**: Call `decode_jwt(&token, secret_b)`.
**Assertion**: Returns `Err(AppError::Jwt(_))` or `Err(AppError::Unauthorized)`.

---

### U09: `test_jwt_decode_malformed_token`
**File**: `src/auth.rs`
**Setup**: `token = "not.a.valid.jwt.at.all"`.
**Action**: Call `decode_jwt(token, "any_secret_32_bytes_long!!!!!!!!")`.
**Assertion**: Returns `Err` — must not panic.

---

### U10: `test_claims_without_tenant_id`
**File**: `src/auth.rs`
**Setup**: Create `Claims { sub: Uuid::new_v4(), tenant_id: None, exp: future }`. Encode.
**Action**: Decode and inspect.
**Assertion**: Decoded `claims.tenant_id` is `None`.

---

### U11: `test_register_payload_validation_missing_email`
**File**: `src/auth.rs`
**Setup**: `RegisterPayload { email: "".to_string(), password: "ValidPass123!".to_string(), name: "Test".to_string() }`.
**Action**: Call the validation function or the handler directly with this payload (using a mock/test state).
**Assertion**: Returns `Err(AppError::Validation(msg))` where `msg` contains `"email"`.

---

### U12: `test_register_payload_validation_short_password`
**File**: `src/auth.rs`
**Setup**: `RegisterPayload { email: "user@test.com".to_string(), password: "ab".to_string(), name: "Test".to_string() }`.
**Action**: Validate.
**Assertion**: Returns `Err(AppError::Validation(msg))` where `msg` contains `"password"`.

---

### U13: `test_create_project_payload_validation_empty_name`
**File**: `src/project.rs`
**Setup**: `CreateProject { name: "".to_string(), description: None }`.
**Action**: Validate.
**Assertion**: Returns `Err(AppError::Validation(msg))` where `msg` contains `"name"`.

---

### U14: `test_create_project_payload_validation_name_too_long`
**File**: `src/project.rs`
**Setup**: `CreateProject { name: "a".repeat(256), description: None }`.
**Action**: Validate.
**Assertion**: Returns `Err(AppError::Validation(msg))` where `msg` contains `"name"` and references length.

---

### U15: `test_app_error_into_response_invalid_credentials`
**File**: `src/error.rs`
**Setup**: `err = AppError::InvalidCredentials`.
**Action**: Call `err.into_response()`.
**Assertion**: Response status is `401 Unauthorized`. Body JSON contains `{"error": "Invalid credentials"}`.

---

### U16: `test_app_error_into_response_unauthorized`
**File**: `src/error.rs`
**Setup**: `err = AppError::Unauthorized`.
**Action**: Call `err.into_response()`.
**Assertion**: Response status is `401`. Body JSON `{"error": "Unauthorized"}`.

---

### U17: `test_app_error_into_response_forbidden`
**File**: `src/error.rs`
**Setup**: `err = AppError::Forbidden`.
**Action**: Call `err.into_response()`.
**Assertion**: Response status is `403`. Body JSON `{"error": "Forbidden"}`.

---

### U18: `test_app_error_into_response_tenant_error`
**File**: `src/error.rs`
**Setup**: `err = AppError::TenantError`.
**Action**: Call `err.into_response()`.
**Assertion**: Response status is `403`. Body JSON `{"error": "Tenant mismatch or missing"}`.

---

### U19: `test_app_error_into_response_not_found`
**File**: `src/error.rs`
**Setup**: `err = AppError::NotFound`.
**Action**: Call `err.into_response()`.
**Assertion**: Response status is `404`. Body JSON `{"error": "Resource not found"}`.

---

### U20: `test_app_error_into_response_validation`
**File**: `src/error.rs`
**Setup**: `err = AppError::Validation("email is required".into())`.
**Action**: Call `err.into_response()`.
**Assertion**: Response status is `400`. Body JSON `{"error": "Validation error: email is required"}`.

---

### U21: `test_app_error_into_response_database_does_not_leak_details`
**File**: `src/error.rs`
**Setup**: Create a synthetic `sqlx::Error` (e.g., via `AppError::Database`). Use `AppError::Database(sqlx::Error::RowNotFound)` or similar constructible variant.
**Action**: Call `err.into_response()`.
**Assertion**: Response status is `500`. Body JSON `{"error": "Internal server error"}` — must NOT contain raw SQL error text.

---

### U22: `test_models_user_partial_eq`
**File**: `src/models.rs`
**Setup**: Create two `User` structs with identical fields including same `Uuid`, same email.
**Action**: `user_a == user_b`.
**Assertion**: Returns `true`. (Verifies `PartialEq` is derived.)

---

### U23: `test_models_project_partial_eq`
**File**: `src/models.rs`
**Setup**: Two identical `Project` structs.
**Action**: `proj_a == proj_b`.
**Assertion**: `true`.

---

### U24: `test_models_tenant_partial_eq`
**File**: `src/models.rs`
**Setup**: Two identical `Tenant` structs.
**Action**: `tenant_a == tenant_b`.
**Assertion**: `true`.

---

## ERROR HANDLING TESTS

---

### E01: `test_error_invalid_credentials_is_triggered_by_wrong_login`
**File**: `src/auth.rs` (unit test, using in-memory/mock)
**Setup**: A user with known hashed password in test state. Login payload with correct email, wrong password.
**Action**: Call `login_handler` (or the service-layer `authenticate_user`).
**Assertion**: Returns `Err(AppError::InvalidCredentials)`.

---

### E02: `test_error_unauthorized_missing_cookie`
**File**: `src/middleware.rs`
**Setup**: Build an Axum `Request` with no `Cookie` header and no `Authorization` header.
**Action**: Call `auth_middleware(req, next)`.
**Assertion**: Returns `Err(AppError::Unauthorized)` or a `401` response.

---

### E03: `test_error_forbidden_tenant_mismatch`
**File**: `src/middleware.rs`
**Setup**: Claims with `tenant_id = Some(uuid_a)`. Request has header `X-Tenant-ID: uuid_b` where `uuid_b != uuid_a`.
**Action**: Call `tenant_middleware`.
**Assertion**: Returns `Err(AppError::Forbidden)` or `Err(AppError::TenantError)`.

---

### E04: `test_error_tenant_error_missing_tenant_on_scoped_route`
**File**: `src/middleware.rs`
**Setup**: Claims with `tenant_id = None`. Request targets a tenant-scoped route (e.g., `/api/v1/projects`).
**Action**: Call `tenant_middleware`.
**Assertion**: Returns `Err(AppError::TenantError)` — status 403.

---

### E05: `test_error_validation_duplicate_email`
**File**: `src/auth.rs` (requires DB or mock)
**Setup**: Insert user with email `"existing@test.com"` into the database (or mock the repository to return a conflict).
**Action**: Call `register_handler` with the same email.
**Assertion**: Returns `Err(AppError::Validation(msg))` where `msg` contains `"email"` and implies duplication. HTTP status 400.

---

### E06: `test_error_not_found_nonexistent_project`
**File**: `src/project.rs`
**Setup**: Authenticated claims with valid tenant. No projects in DB.
**Action**: Call a `get_project` handler (if exists) with random `Uuid`, OR call `list_projects` and assert empty — then attempt to get by specific id.
**Assertion**: Returns `Err(AppError::NotFound)` — status 404.

---

### E07: `test_error_jwt_from_conversion`
**File**: `src/error.rs`
**Setup**: Create a `jsonwebtoken::errors::Error` (decode an invalid token to produce one).
**Action**: Convert via `AppError::from(jwt_err)`.
**Assertion**: Matches `AppError::Jwt(_)`.

---

## INTEGRATION TESTS

All integration tests live in `backend/tests/integration_test.rs` and use the `TestApp` helper.

---

### I01: `test_full_registration_and_login_flow`
**Setup**: `spawn_app()`. No users in DB.
**Action**:
1. `POST /api/v1/auth/register` with `{ "email": "newuser@test.com", "password": "SecurePass123!", "name": "Test User" }`.
2. Assert response status `200`. Assert body contains `"id"`, `"email"`, `"name"`. Assert body does NOT contain `"password"` or `"password_hash"`.
3. `POST /api/v1/auth/login` with `{ "email": "newuser@test.com", "password": "SecurePass123!" }`.
4. Assert response status `200`. Assert `Set-Cookie` header exists, contains `__session=`, contains `HttpOnly`, contains `SameSite`.
5. Extract the `__session` cookie value.
6. `GET /api/v1/auth/me` with `Cookie: __session={token}`.
7. Assert response status `200`. Assert body `"email"` == `"newuser@test.com"`.

---

### I02: `test_organization_creation_and_tenant_scoping`
**Setup**: `spawn_app()`. Register + login a user (reuse flow from I01). Extract cookie.
**Action**:
1. `POST /api/v1/organizations` with `Cookie: __session={token}` and body `{ "name": "Acme Corp" }`.
2. Assert response status `201`. Assert body contains `"id"` (this is the `tenant_id`), `"name"` == `"Acme Corp"`, `"owner_id"` matches the registered user's id.
3. Extract `org_id` from response.
4. `POST /api/v1/auth/set-tenant` (or however tenant switching works — e.g., `POST /api/v1/auth/switch-tenant` with body `{ "tenant_id": "{org_id}" }`) — this should issue a new JWT cookie with `tenant_id` embedded.
5. Assert new `Set-Cookie: __session` with updated token.

---

### I03: `test_project_crud_tenant_isolated`
**Setup**: `spawn_app()`. Create two users (User A, User B). Each creates their own organization (Org A, Org B). Each switches to their org.
**Action**:
1. **User A**: `POST /api/v1/projects` with body `{ "name": "Project Alpha" }` using User A's cookie (which has Org A's `tenant_id`).
2. Assert `201`. Assert