use axum::{
    extract::{ConnectInfo, State},
    http::{HeaderMap, StatusCode},
    Json,
};
use serde::Serialize;
use shared::NewLead;
use std::{net::SocketAddr, time::Duration};

use crate::{errors::ApiError, state::AppState};

#[derive(Debug, Serialize)]
pub struct LeadResponse {
    pub message: &'static str,
}

pub async fn create_lead(
    State(state): State<AppState>,
    ConnectInfo(remote): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(input): Json<NewLead>,
) -> Result<(StatusCode, Json<LeadResponse>), ApiError> {
    let ip = if state.trust_proxy_headers {
        headers
            .get("x-real-ip")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.parse().ok())
            .unwrap_or(remote.ip())
    } else {
        remote.ip()
    };
    frontend::server_fns::check_rate_limit("lead", ip, 5, Duration::from_secs(600)).map_err(
        |error| match error {
            frontend::server_fns::RateLimitError::Exceeded => {
                ApiError::from(shared::error::DomainError::RateLimited)
            }
            frontend::server_fns::RateLimitError::Unavailable => ApiError::from(
                shared::error::DomainError::Storage("Rate limiter is unavailable".to_owned()),
            ),
        },
    )?;

    if input.is_spam() {
        return Ok((
            StatusCode::CREATED,
            Json(LeadResponse {
                message: "Your request has been received.",
            }),
        ));
    }

    let lead = input.validated()?;

    state.lead_repo.insert(lead).await.map_err(ApiError::from)?;

    Ok((
        StatusCode::CREATED,
        Json(LeadResponse {
            message: "Your request has been received.",
        }),
    ))
}
