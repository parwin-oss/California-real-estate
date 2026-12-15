use axum::{extract::State, Extension, Json};
use serde::Serialize;
use sqlx::FromRow;

use crate::{auth::session::AdminIdentity, errors::ApiError, state::AppState};

#[derive(Debug, Serialize, FromRow)]
pub struct DashboardSummary {
    pub total_portfolio_volume: String,
    pub total_properties: i64,
    pub active_listings: i64,
    pub featured_listings: i64,
    pub pending_listings: i64,
    pub sold_listings: i64,
    pub pending_sold_listings: i64,
    pub draft_properties: i64,
    pub inactive_properties: i64,
    pub total_inquiries: i64,
    pub recent_inquiries: i64,
    pub new_inquiries: i64,
}

pub async fn get_dashboard_summary(
    State(state): State<AppState>,
    Extension(_admin): Extension<AdminIdentity>,
) -> Result<Json<DashboardSummary>, ApiError> {
    let summary = sqlx::query_as::<_, DashboardSummary>(
        r#"
SELECT
    COALESCE((SELECT SUM(price::NUMERIC) FROM listings WHERE is_demo = FALSE), 0)::TEXT AS total_portfolio_volume,
    (SELECT COUNT(*) FROM listings WHERE is_demo = FALSE) AS total_properties,
    (SELECT COUNT(*) FROM listings WHERE is_demo = FALSE AND status = 'active') AS active_listings,
    (SELECT COUNT(*) FROM listings WHERE is_demo = FALSE AND is_featured = TRUE) AS featured_listings,
    (SELECT COUNT(*) FROM listings WHERE is_demo = FALSE AND status = 'pending') AS pending_listings,
    (SELECT COUNT(*) FROM listings WHERE is_demo = FALSE AND status = 'sold') AS sold_listings,
    (SELECT COUNT(*) FROM listings WHERE is_demo = FALSE AND status IN ('pending', 'sold')) AS pending_sold_listings,
    (SELECT COUNT(*) FROM listings WHERE is_demo = FALSE AND status = 'draft') AS draft_properties,
    (SELECT COUNT(*) FROM listings WHERE is_demo = FALSE AND status IN ('inactive', 'withdrawn')) AS inactive_properties,
    (SELECT COUNT(*) FROM leads) AS total_inquiries,
    (SELECT COUNT(*) FROM leads WHERE created_at >= NOW() - INTERVAL '7 days') AS recent_inquiries,
    (SELECT COUNT(*) FROM leads WHERE inquiry_status = 'new') AS new_inquiries
"#,
    )
    .fetch_one(&state.db)
    .await
    .map_err(|error| {
        tracing::error!("Could not load admin dashboard summary: {error}");
        shared::error::DomainError::Storage("Could not load dashboard summary".to_owned())
    })?;
    Ok(Json(summary))
}
