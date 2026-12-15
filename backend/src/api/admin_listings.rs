use std::fs;

use super::upload_paths::{
    listing_media_directory, listing_media_file_path, stored_listing_image_file_path,
};
use crate::{auth::session::AdminIdentity, errors::ApiError, state::AppState};
use axum::{
    extract::{Extension, Path, Query, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use shared::{admin_listing::AdminListingInput, error::DomainError};

#[derive(Debug, Deserialize)]
pub struct AdminPagination {
    pub page: Option<i64>,
    pub per_page: Option<i64>,
}

impl AdminPagination {
    fn normalized(self) -> (i64, i64) {
        (
            self.page.unwrap_or(1).max(1),
            self.per_page.unwrap_or(20).clamp(1, 100),
        )
    }
}

pub async fn list_admin_listings(
    State(state): State<AppState>,
    Extension(_admin): Extension<AdminIdentity>,
    Query(pagination): Query<AdminPagination>,
) -> Result<Json<impl serde::Serialize>, ApiError> {
    let (page, per_page) = pagination.normalized();

    let result = state.admin_listing_repo.list_all(page, per_page).await?;

    Ok(Json(result))
}

pub async fn create_admin_listing(
    State(state): State<AppState>,
    Extension(_admin): Extension<AdminIdentity>,
    Json(input): Json<AdminListingInput>,
) -> Result<(StatusCode, Json<impl serde::Serialize>), ApiError> {
    let listing = state.admin_listing_repo.create(input).await?;

    Ok((StatusCode::CREATED, Json(listing)))
}

pub async fn update_admin_listing(
    State(state): State<AppState>,
    Extension(_admin): Extension<AdminIdentity>,
    Path(id): Path<i64>,
    Json(input): Json<AdminListingInput>,
) -> Result<Json<impl serde::Serialize>, ApiError> {
    if id <= 0 {
        return Err(ApiError::from(DomainError::NotFound));
    }

    let listing = state
        .admin_listing_repo
        .update(id, input)
        .await?
        .ok_or(DomainError::NotFound)?;

    Ok(Json(listing))
}

pub async fn delete_admin_listing(
    State(state): State<AppState>,
    Extension(_admin): Extension<AdminIdentity>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    if id <= 0 {
        return Err(ApiError::from(DomainError::NotFound));
    }

    let mut transaction = state.db.begin().await.map_err(|error| {
        tracing::error!("Could not start property deletion: {error}");
        DomainError::Storage("Could not delete property".to_owned())
    })?;
    let listing_exists: Option<i64> =
        sqlx::query_scalar("SELECT id FROM listings WHERE id = $1 AND is_demo = FALSE FOR UPDATE")
            .bind(id)
            .fetch_optional(&mut *transaction)
            .await
            .map_err(|error| {
                tracing::error!("Could not lock property for deletion: {error}");
                DomainError::Storage("Could not delete property".to_owned())
            })?;

    if listing_exists.is_none() {
        return Err(ApiError::from(DomainError::NotFound));
    }

    let image_paths: Vec<(String, String)> =
        sqlx::query_as("SELECT path, thumbnail_path FROM listing_images WHERE listing_id = $1")
            .bind(id)
            .fetch_all(&mut *transaction)
            .await
            .map_err(|error| {
                tracing::error!("Could not retrieve property images before deletion: {error}");
                DomainError::Storage("Could not delete property".to_owned())
            })?;

    sqlx::query("DELETE FROM listings WHERE id = $1 AND is_demo = FALSE")
        .bind(id)
        .execute(&mut *transaction)
        .await
        .map_err(|error| {
            tracing::error!("Could not delete property record: {error}");
            DomainError::Storage("Could not delete property".to_owned())
        })?;
    transaction.commit().await.map_err(|error| {
        tracing::error!("Could not commit property deletion: {error}");
        DomainError::Storage("Could not delete property".to_owned())
    })?;

    for stored_path in image_paths
        .into_iter()
        .flat_map(|(path, thumbnail)| [path, thumbnail])
    {
        let Some(file_path) =
            stored_listing_image_file_path(state.upload_dir.as_ref(), id, &stored_path)
        else {
            tracing::warn!("Skipped deleting a property image with an invalid stored path");
            continue;
        };
        if let Err(error) = fs::remove_file(file_path) {
            if error.kind() != std::io::ErrorKind::NotFound {
                tracing::warn!("Could not remove property image file: {error}");
            }
        }
    }

    let video_directory = listing_media_directory(state.upload_dir.as_ref(), id);
    let video_paths = match video_directory.as_ref().map(fs::read_dir).transpose() {
        Ok(Some(entries)) => entries
            .filter_map(|entry| match entry {
                Ok(entry) => Some(entry.path()),
                Err(error) => {
                    tracing::warn!("Could not inspect property media during deletion: {error}");
                    None
                }
            })
            .filter(|path| path.extension().is_some_and(|extension| extension == "mp4"))
            .collect::<Vec<_>>(),
        Ok(None) => Vec::new(),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(error) => {
            tracing::warn!("Could not inspect property videos during deletion: {error}");
            Vec::new()
        }
    };
    for candidate in video_paths {
        let Some(filename) = candidate.file_name().and_then(|name| name.to_str()) else {
            tracing::warn!("Skipped deleting a property video with an invalid filename");
            continue;
        };
        let Some(path) = listing_media_file_path(state.upload_dir.as_ref(), id, filename) else {
            tracing::warn!("Skipped deleting a property video outside its upload directory");
            continue;
        };
        if let Err(error) = fs::remove_file(path) {
            if error.kind() != std::io::ErrorKind::NotFound {
                tracing::warn!("Could not remove property video file: {error}");
            }
        }
    }

    Ok(StatusCode::NO_CONTENT)
}
