//! Shared domain models, request/response types, and JWT claims.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// JWT claims stored inside the `__session` cookie.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Claims {
    /// Subject — the user's UUID.
    pub sub: Uuid,
    /// Active tenant (organization) UUID. `None` if the user has no active tenant.
    pub tenant_id: Option<Uuid>,
    /// Expiration timestamp (Unix seconds).
    pub exp: usize,
    /// Issued-at timestamp (Unix seconds).
    pub iat: usize,
}

/// Tenant context injected into request extensions by [`crate::middleware::tenant_middleware`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TenantContext {
    /// The validated tenant UUID for this request.
    pub tenant_id: Uuid,
}

/// A user account.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct User {
    pub id: Uuid,
    pub email: String,
    pub name: String,
    pub password_hash: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Public-facing user representation (no password hash).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UserResponse {
    pub id: Uuid,
    pub email: String,
    pub name: String,
    pub created_at: DateTime<Utc>,
}

impl From<User> for UserResponse {
    fn from(u: User) -> Self {
        Self {
            id: u.id,
            email: u.email,
            name: u.name,
            created_at: u.created_at,
        }
    }
}

/// A tenant / organisation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Tenant {
    pub id: Uuid,
    pub name: String,
    pub owner_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// A project scoped to a tenant.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Project {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub tenant_id: Uuid,
    pub owner_id: Uuid,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

// ──────────────────── Request payloads ────────────────────

/// Payload for `POST /api/v1/auth/register`.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct RegisterPayload {
    pub email: String,
    pub password: String,
    pub name: String,
}

/// Payload for `POST /api/v1/auth/login`.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct LoginPayload {
    pub email: String,
    pub password: String,
}

/// Payload for `POST /api/v1/auth/switch-tenant`.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct SwitchTenantPayload {
    pub tenant_id: Uuid,
}

/// Payload for `POST /api/v1/organizations`.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct CreateTenantPayload {
    pub name: String,
}

/// Payload for `POST /api/v1/projects`.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct CreateProject {
    pub name: String,
    pub description: Option<String>,
}

// ──────────────────── Response types ────────────────────

/// Generic success message response.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MessageResponse {
    pub message: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_models_user_partial_eq() {
        let now = Utc::now();
        let id = Uuid::new_v4();
        let user_a = User {
            id,
            email: "a@test.com".into(),
            name: "Alice".into(),
            password_hash: "hash".into(),
            created_at: now,
            updated_at: now,
        };
        let user_b = user_a.clone();
        assert_eq!(user_a, user_b);
    }

    #[test]
    fn test_models_project_partial_eq() {
        let now = Utc::now();
        let proj_a = Project {
            id: Uuid::new_v4(),
            name: "Alpha".into(),
            description: None,
            tenant_id: Uuid::new_v4(),
            owner_id: Uuid::new_v4(),
            created_at: now,
            updated_at: now,
        };
        let proj_b = proj_a.clone();
        assert_eq!(proj_a, proj_b);
    }

    #[test]
    fn test_models_tenant_partial_eq() {
        let now = Utc::now();
        let tenant_a = Tenant {
            id: Uuid::new_v4(),
            name: "Acme".into(),
            owner_id: Uuid::new_v4(),
            created_at: now,
            updated_at: now,
        };
        let tenant_b = tenant_a.clone();
        assert_eq!(tenant_a, tenant_b);
    }
}