use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde::Deserialize;
use shared::{listing::ListingFilter, Category};

use crate::{errors::ApiError, state::AppState};

#[derive(Debug, Deserialize)]
pub struct ListingQuery {
    pub q: Option<String>,
    pub category: Option<String>,
    pub city: Option<String>,
    pub status: Option<String>,
    pub min_price: Option<i64>,
    pub max_price: Option<i64>,
    pub beds: Option<i32>,
    pub min_bath: Option<f32>,
    pub sort: Option<String>,
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

impl From<ListingQuery> for ListingFilter {
    fn from(query: ListingQuery) -> Self {
        Self {
            q: query.q,
            category: query.category.as_deref().and_then(Category::parse),
            city: query.city,
            status: query.status,
            min_price: query.min_price,
            max_price: query.max_price,
            beds: query.beds,
            min_bath: query.min_bath,
            sort: query.sort,
            page: query.page.unwrap_or(1),
            per_page: query.per_page.unwrap_or(12),
        }
    }
}

pub async fn search_listings(
    State(state): State<AppState>,
    Query(query): Query<ListingQuery>,
) -> Result<Json<impl serde::Serialize>, ApiError> {
    let mut filter: ListingFilter = query.into();
    filter.normalize();
    filter.validate()?;
    let result = state.listing_repo.search(&filter).await?;

    Ok(Json(result))
}

pub async fn get_listing(
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<Json<impl serde::Serialize>, ApiError> {
    if id <= 0 {
        return Err(ApiError::from(shared::error::DomainError::NotFound));
    }

    let listing = state
        .listing_repo
        .find_by_id(id)
        .await?
        .ok_or(shared::error::DomainError::NotFound)?;

    Ok(Json(listing))
}
