**StealthForge Specification — SaaS Starter Kit**

**1. Project Name and one-line description**  
**Project Name**: `saasforge`  
**Description**: A full-stack SaaS starter kit with Rust Axum 0.7 backend + Next.js 15 (App Router) frontend, implementing JWT authentication in httpOnly cookies, strict multi-tenancy via `tenant_id`, and billing placeholder endpoints.

**2. Architecture Overview**

**Layers**:
- **Handlers** → **Services** → **Repositories** (SQLx) → PostgreSQL
- **Middleware stack** (order matters): `TraceLayer` → `CorsLayer` → `auth_middleware` → `tenant_middleware`

**Text Data Flow**:
```
Browser (Next.js) 
→ fetch/axios with Cookie: __session 
→ tower-http (CORS+Trace) 
→ auth_middleware (validate JWT, insert Claims into extensions) 
→ tenant_middleware (require & validate tenant_id, insert TenantContext) 
→ Handler (project/billing) 
→ Service → Repository (all queries filter by tenant_id) 
→ SQLx → Postgres
```

**Key Abstractions**:
- `Claims` (JWT payload containing `sub` + `tenant_id`)
- `TenantContext` (extracted from request extensions)
- All tenant-owned tables MUST have `tenant_id UUID NOT NULL` column
- `AppState` contains `PgPool` and `Config`
- httpOnly cookie `__session` holds JWT (refresh tokens stubbed)

**3. Tech Stack (exact versions & features)**

**Backend (Cargo.toml)**:
```toml
[dependencies]
axum = "0.7"
tokio = { version = "1.38", features = ["full"] }
tower = "0.4"
tower-http = { version = "0.5", features = ["cors", "trace"] }
sqlx = { version = "0.8", features = ["runtime-tokio-rustls", "postgres", "chrono", "uuid", "migrate", "macros", "offline"] }
jsonwebtoken = "9.3"
argon2 = "0.5"
chrono = { version = "0.4", features = ["serde"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
uuid = { version = "1.8", features = ["v4", "serde"] }
dotenvy = "0.15"
thiserror = "1.0"
```

**Frontend**:
- Next.js 15.0 (App Router)
- React 19
- TypeScript 5.5
- Tailwind CSS 3.4
- shadcn/ui + lucide-react
- Axios with interceptors

**4. Module Structure (Rust backend — SINGLE SOURCE OF TRUTH)**

```
backend/
├── Cargo.toml
├── sqlx-data.json
├── migrations/                  # SQLx migrations (will be created by coder)
├── src/
│   ├── lib.rs                   # MUST contain pub mod for EVERY module below
│   ├── main.rs                  # Server startup + CLI entry point
│   ├── config.rs
│   ├── error.rs
│   ├── models.rs
│   ├── state.rs
│   ├── auth.rs
│   ├── tenant.rs
│   ├── project.rs
│   ├── billing.rs
│   └── middleware.rs
└── tests/
    └── integration_test.rs
```

**Frontend structure** (Coder must create exactly these files):
```
frontend/
├── app/
│   ├── layout.tsx
│   ├── page.tsx                    # Landing
│   ├── login/page.tsx
│   ├── register/page.tsx
│   ├── dashboard/page.tsx
│   ├── organizations/page.tsx
│   ├── projects/page.tsx
│   └── billing/page.tsx
├── components/
│   ├── ui/                         # shadcn components
│   └── TenantSwitcher.tsx
├── lib/
│   ├── api.ts                      # axios instance + interceptors
│   └── auth.ts
├── types/
│   └── index.ts
└── tailwind.config.ts
```

**lib.rs MUST contain**:
```rust
pub mod config;
pub mod error;
pub mod models;
pub mod state;
pub mod auth;
pub mod tenant;
pub mod project;
pub mod billing;
pub mod middleware;
```

**5. Public API (exact signatures)**

```rust
// src/state.rs
#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: Config,
}

// src/auth.rs
pub async fn register_handler(
    State(state): State<AppState>,
    Json(payload): Json<RegisterPayload>,
) -> Result<Json<UserResponse>, AppError>;

pub async fn login_handler(
    State(state): State<AppState>,
    Json(payload): Json<LoginPayload>,
) -> Result<Response, AppError>;  // sets __session cookie

// src/middleware.rs
pub async fn auth_middleware(
    req: Request<Body>,
    next: Next,
) -> Result<Response, AppError>;

pub async fn tenant_middleware(
    Extension(claims): Extension<Claims>,
    req: Request<Body>,
    next: Next,
) -> Result<Response, AppError>;

// src/project.rs
pub async fn create_project(
    Extension(claims): Extension<Claims>,
    State(state): State<AppState>,
    Json(payload): Json<CreateProject>,
) -> Result<Json<Project>, AppError>;

pub async fn list_projects(
    Extension(claims): Extension<Claims>,
    State(state): State<AppState>,
) -> Result<Json<Vec<Project>>, AppError>;
```

**6. Error Handling**

```rust
// src/error.rs
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Invalid credentials")]
    InvalidCredentials,
    #[error("Unauthorized")]
    Unauthorized,
    #[error("Forbidden")]
    Forbidden,
    #[error("Tenant mismatch or missing")]
    TenantError,
    #[error("Resource not found")]
    NotFound,
    #[error("Database error")]
    Database(#[from] sqlx::Error),
    #[error("JWT error")]
    Jwt(#[from] jsonwebtoken::errors::Error),
    #[error("Validation error: {0}")]
    Validation(String),
}

impl IntoResponse for AppError { ... } // maps to correct HTTP status
```

All handler and service functions return `Result<T, AppError>`.

**7. Success Criteria (concrete acceptance tests)**

1. `POST /api/v1/auth/register` with valid email/password → returns 200 + `UserResponse`, user exists in DB.
2. `POST /api/v1/auth/login` with correct credentials → returns 200 and sets `Set-Cookie: __session=...; HttpOnly; Secure; SameSite=Strict`.
3. `POST /api/v1/organizations` (authenticated) → creates tenant with correct `owner_id`, returns 201.
4. `POST /api/v1/projects` with valid JWT containing `tenant_id` → project is created with matching `tenant_id`, returns 201.
5. `GET /api/v1/projects` → returns only projects belonging to the JWT's `tenant_id` (isolation test).
6. `docker compose up --build` succeeds, runs migrations, and both `cargo run` and `npm run dev` start without missing dependencies.

**8. Edge Cases to handle**

1. Request to protected route with missing or invalid `__session` cookie → must return 401.
2. JWT with expired `exp` claim → must return 401.
3. Valid JWT but `tenant_id` is `None` when accessing tenant-scoped route → 403.
4. Valid JWT but `tenant_id` in JWT does not match `X-Tenant-ID` header (if sent) → 403.
5. Attempt to create project with a `tenant_id` the user does not own → 403.
6. Duplicate email registration → must return 400 with `Validation` error.
7. SQLx queries must use parameterized queries (no string interpolation).

**Non-negotiable Rules for Coder**:
- Follow exact file names and `pub mod` declarations in `lib.rs`.
- All tenant-scoped queries MUST include `WHERE tenant_id = $1`.
- All structs used in tests (`Project`, `Tenant`, etc.) MUST derive `PartialEq, Eq`.
- Use `argon2` with default params for password hashing.
- Use `chrono::Utc` for all timestamps.
- Cookie name MUST be `__session` and `httpOnly: true`.

This document is the **single source of truth**. All subsequent agents (Coder, Tester) must follow it exactly.