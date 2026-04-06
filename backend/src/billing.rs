//! Billing stub endpoints — placeholder for Stripe integration.

use axum::{extract::State, http::StatusCode, response::IntoResponse, Extension, Json};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    error::AppError,
    models::{Claims, TenantContext},
    state::AppState,
};

/// Subscription status response (stub).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SubscriptionResponse {
    pub tenant_id: Uuid,
    pub plan: String,
    pub status: String,
    pub current_period_end: Option<String>,
    pub message: String,
}

/// Webhook acknowledgement response.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WebhookResponse {
    pub received: bool,
    pub message: String,
}

/// `GET /api/v1/billing/subscription` — return the current subscription stub.
pub async fn get_subscription(
    Extension(_claims): Extension<Claims>,
    Extension(ctx): Extension<TenantContext>,
    State(_state): State<AppState>,
) -> Result<Json<SubscriptionResponse>, AppError> {
    // Stub: always returns a free-tier plan
    Ok(Json(SubscriptionResponse {
        tenant_id: ctx.tenant_id,
        plan: "free".to_string(),
        status: "active".to_string(),
        current_period_end: None,
        message: "Billing integration is a stub — connect Stripe to enable real billing."
            .to_string(),
    }))
}

/// `POST /api/v1/billing/webhook` — receive billing provider webhooks (stub).
///
/// In production this would validate the Stripe-Signature header and process events.
pub async fn billing_webhook(
    State(_state): State<AppState>,
    body: axum::body::Bytes,
) -> Result<impl IntoResponse, AppError> {
    tracing::info!(
        bytes = body.len(),
        "Received billing webhook (stub — not processed)"
    );

    Ok((
        StatusCode::OK,
        Json(WebhookResponse {
            received: true,
            message: "Webhook received. Real processing not yet implemented.".to_string(),
        }),
    ))
}