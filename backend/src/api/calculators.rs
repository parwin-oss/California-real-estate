use axum::{
    extract::{Extension, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use crate::{auth::session::AdminIdentity, errors::ApiError, state::AppState};
use shared::error::DomainError;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct CalculatorConfig {
    pub calculator_key: String,
    pub title: String,
    pub description: String,
    pub enabled: bool,
    pub position: i32,
    pub default_home_price: i64,
    pub default_down_payment_percent: f32,
    pub default_interest_rate: f32,
    pub default_term_years: i32,
    pub default_property_tax: i64,
    pub default_insurance: i64,
    pub default_hoa: i64,
}

pub async fn get_mortgage_calculator(
    State(state): State<AppState>,
) -> Result<Json<CalculatorConfig>, ApiError> {
    let config = sqlx::query_as::<_, CalculatorConfig>(
        r#"
SELECT calculator_key, title, description, enabled, position,
       default_home_price, default_down_payment_percent, default_interest_rate,
       default_term_years, default_property_tax, default_insurance, default_hoa
FROM calculator_configs
WHERE calculator_key = 'mortgage' AND enabled = TRUE
"#,
    )
    .fetch_optional(&state.db)
    .await
    .map_err(|error| {
        tracing::error!("Could not load mortgage calculator configuration: {error}");
        ApiError::from(DomainError::Storage(
            "Could not load calculator configuration".into(),
        ))
    })?;

    config
        .ok_or_else(|| ApiError::from(DomainError::NotFound))
        .map(Json)
}

pub async fn get_calculator_admin(
    State(state): State<AppState>,
    Extension(_admin): Extension<AdminIdentity>,
) -> Result<Json<CalculatorConfig>, ApiError> {
    let config = sqlx::query_as::<_, CalculatorConfig>(
        r#"
SELECT calculator_key, title, description, enabled, position,
       default_home_price, default_down_payment_percent, default_interest_rate,
       default_term_years, default_property_tax, default_insurance, default_hoa
FROM calculator_configs
WHERE calculator_key = 'mortgage'
"#,
    )
    .fetch_optional(&state.db)
    .await
    .map_err(|error| {
        tracing::error!("Could not load admin calculator configuration: {error}");
        ApiError::from(DomainError::Storage(
            "Could not load calculator configuration".into(),
        ))
    })?;

    config
        .ok_or_else(|| ApiError::from(DomainError::NotFound))
        .map(Json)
}

#[derive(Debug, Deserialize)]
pub struct CalculatorUpdate {
    pub title: String,
    pub description: String,
    pub enabled: bool,
    pub position: i32,
    pub default_home_price: i64,
    pub default_down_payment_percent: f32,
    pub default_interest_rate: f32,
    pub default_term_years: i32,
    pub default_property_tax: i64,
    pub default_insurance: i64,
    pub default_hoa: i64,
}

pub async fn update_calculator_admin(
    State(state): State<AppState>,
    Extension(_admin): Extension<AdminIdentity>,
    Json(input): Json<CalculatorUpdate>,
) -> Result<(StatusCode, Json<CalculatorConfig>), ApiError> {
    let title = input.title.trim();
    let description = input.description.trim();
    if title.is_empty() || title.len() > 160 {
        return Err(
            DomainError::Validation("Enter a calculator title of 1–160 characters".into()).into(),
        );
    }
    if description.len() > 1000 {
        return Err(DomainError::Validation("Calculator description is too long".into()).into());
    }
    if !(0..=100).contains(&input.position) {
        return Err(
            DomainError::Validation("Section position must be between 0 and 100".into()).into(),
        );
    }
    if input.default_home_price < 0
        || !(0.0..=100.0).contains(&input.default_down_payment_percent)
        || !(0.0..=30.0).contains(&input.default_interest_rate)
        || !(1..=40).contains(&input.default_term_years)
        || input.default_property_tax < 0
        || input.default_insurance < 0
        || input.default_hoa < 0
    {
        return Err(
            DomainError::Validation("Calculator defaults contain an invalid value".into()).into(),
        );
    }

    let config = sqlx::query_as::<_, CalculatorConfig>(
        r#"
UPDATE calculator_configs
SET title = $1, description = $2, enabled = $3, position = $4,
    default_home_price = $5, default_down_payment_percent = $6,
    default_interest_rate = $7, default_term_years = $8,
    default_property_tax = $9, default_insurance = $10, default_hoa = $11,
    updated_at = NOW()
WHERE calculator_key = 'mortgage'
RETURNING calculator_key, title, description, enabled, position,
          default_home_price, default_down_payment_percent, default_interest_rate,
          default_term_years, default_property_tax, default_insurance, default_hoa
"#,
    )
    .bind(title)
    .bind(description)
    .bind(input.enabled)
    .bind(input.position)
    .bind(input.default_home_price)
    .bind(input.default_down_payment_percent)
    .bind(input.default_interest_rate)
    .bind(input.default_term_years)
    .bind(input.default_property_tax)
    .bind(input.default_insurance)
    .bind(input.default_hoa)
    .fetch_optional(&state.db)
    .await
    .map_err(|error| {
        tracing::error!("Could not update mortgage calculator configuration: {error}");
        ApiError::from(DomainError::Storage(
            "Could not update calculator configuration".into(),
        ))
    })?
    .ok_or_else(|| ApiError::from(DomainError::NotFound))?;

    Ok((StatusCode::OK, Json(config)))
}
