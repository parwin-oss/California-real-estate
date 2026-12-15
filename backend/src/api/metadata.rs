use axum::{extract::State, Json};
use serde::Serialize;
use shared::Category;

use crate::{errors::ApiError, state::AppState};

#[derive(Debug, Serialize)]
pub struct CategoryItem {
    pub category: Category,
    pub label: String,
    pub slug: String,
    pub count: i64,
}

#[derive(Debug, Serialize)]
pub struct CityItem {
    pub city: String,
    pub count: i64,
}

pub async fn get_categories(
    State(state): State<AppState>,
) -> Result<Json<Vec<CategoryItem>>, ApiError> {
    let counts = state.listing_repo.category_counts().await?;

    let items = Category::ALL
        .iter()
        .map(|category| {
            let count = counts
                .iter()
                .find(|item| item.category == *category)
                .map(|item| item.count)
                .unwrap_or(0);

            CategoryItem {
                category: *category,
                label: category.label().to_owned(),
                slug: category.as_str().to_owned(),
                count,
            }
        })
        .collect();

    Ok(Json(items))
}

pub async fn get_cities(State(state): State<AppState>) -> Result<Json<Vec<CityItem>>, ApiError> {
    let counts = state.listing_repo.city_counts().await?;

    let items = counts
        .into_iter()
        .map(|item| CityItem {
            city: item.city,
            count: item.count,
        })
        .collect();

    Ok(Json(items))
}
