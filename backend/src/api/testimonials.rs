use axum::{extract::State, Json};
use shared::Testimonial;

use crate::{errors::ApiError, state::AppState};

pub async fn list_public_testimonials(
    State(state): State<AppState>,
) -> Result<Json<Vec<Testimonial>>, ApiError> {
    Ok(Json(state.testimonial_repo.list_public().await?))
}
