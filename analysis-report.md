# StealthForge Analysis Report

## Mode: Auto

## Codebase Analysis

🌱 Greenfield project — no legacy code to analyze.

## Refined Mission

REFINED MISSION (auto-analyzed)

Original: Generate a complete SaaS starter kit in Rust (Axum) + Next.js 15 with auth, multi-tenancy, and billing stubs

Codebase Insights:
🌱 Greenfield project — no legacy code to analyze.

Refined Scope:
**Refined Mission Specification**

**1. Output Type**  
Full-stack SaaS starter kit consisting of:
- Rust Axum REST API (backend)
- Next.js 15 (App Router) frontend

**2. Target Language & Exact Stack (with versions)**

**Backend (Rust)**
- Rust 1.80+
- Axum 0.7
- Tokio 1.38
- Tower 0.4
- SQLx 0.8 (PostgreSQL, offline mode)
- jsonwebtoken 9.3
- argon2 0.5
- chrono 0.4
- serde 1.0 + serde_json
- tower-http 0.5 (CORS, trace)
- dotenvy 0.15

**Frontend**
- Next.js 15.0 (App Router)
- React 19
- TypeScript 5.5
- Tailwind CSS 3.4
- shadcn/ui + lucide-react
- Axios (or native fetch with interceptors)

**3. Scope Boundaries**

**IS included:**
- User registration, login, logout with JWT + httpOnly cookies
- Multi-tenancy via `tenant_id` (organization model) with middleware enforcement
- Tenant-scoped CRUD endpoints (example: `/api/projects`)
- Billing stubs: `/api/billing/subscription`, `/api/billing/webhook` (placeholder)
- Basic frontend pages: login, register, dashboard, tenant switcher, billing page
- SQLx migrations and seed data
- Docker Compose (app + postgres)
- Environment-based configuration

**IS NOT included:**
- Real Stripe integration or actual payment processing
- Email service / verification
- Role-based permissions beyond tenant owner/member
- WebSockets or real-time features
- Production deployment (Dockerfile is included, but no CI/CD or infra code)
- Comprehensive test suite

**4. Concrete Acceptance Criteria**
- All authenticated routes reject requests without valid JWT or mismatched `tenant_id`
- User can create an account, create an organization, switch organizations, and see isolated data
- Backend returns consistent tenant-scoped responses and proper 401/403 errors
- Frontend dashboard loads only after authentication and displays current tenant context
- `docker compose up` + `cargo run` + `npm run dev` brings up a working system with no missing dependencies

**5. Explicit Assumptions**
- PostgreSQL 16 is the database
- Multi-tenancy is implemented via `tenant_id` column on all tenant-owned tables + middleware
- JWT is stored in httpOnly cookie named `__session`; refresh tokens are stubbed
- All API routes are under `/api/v1`
- Tailwind + shadcn/ui is the UI stack (no custom design system required)

This specification is now unambiguous and ready for implementation once you explicitly confirm.