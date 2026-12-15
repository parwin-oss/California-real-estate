use std::fs;

use super::upload_paths::listing_media_file_path;
use axum::{
    body::Bytes,
    extract::{Extension, Path, State},
    http::{header, HeaderMap, StatusCode},
    Json,
};
use rand::{rngs::OsRng, RngCore};
use serde::Serialize;

use crate::{auth::session::AdminIdentity, errors::ApiError, state::AppState};

pub const MAX_VIDEO_BYTES: usize = 100 * 1024 * 1024;

#[derive(Debug, Serialize)]
pub struct UploadedVideo {
    pub url: String,
}

fn validation_error() -> ApiError {
    shared::error::DomainError::Validation(
        "Upload a valid MP4 video no larger than 100 MB.".to_owned(),
    )
    .into()
}

fn valid_video_filename(filename: &str) -> bool {
    filename.len() == 36
        && filename.strip_suffix(".mp4").is_some_and(|stem| {
            stem.bytes()
                .all(|byte| byte.is_ascii_hexdigit() && !byte.is_ascii_uppercase())
        })
}

pub async fn upload_listing_video(
    State(state): State<AppState>,
    Extension(_admin): Extension<AdminIdentity>,
    Path(listing_id): Path<i64>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<(StatusCode, Json<UploadedVideo>), ApiError> {
    if listing_id <= 0
        || body.len() < 12
        || body.len() > MAX_VIDEO_BYTES
        || body.get(4..8) != Some(b"ftyp")
        || headers
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .is_none_or(|value| {
                !value
                    .split(';')
                    .next()
                    .is_some_and(|kind| kind.trim().eq_ignore_ascii_case("video/mp4"))
            })
    {
        return Err(validation_error());
    }

    let listing_exists: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM listings WHERE id = $1 AND is_demo = FALSE)",
    )
    .bind(listing_id)
    .fetch_one(&state.db)
    .await
    .map_err(|error| {
        tracing::error!("Could not verify property before video upload: {error}");
        shared::error::DomainError::Storage("Could not upload property video".to_owned())
    })?;
    if !listing_exists {
        return Err(shared::error::DomainError::NotFound.into());
    }

    let mut random = [0_u8; 16];
    OsRng.fill_bytes(&mut random);
    let filename = random
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let directory = state
        .upload_dir
        .join("listings")
        .join(listing_id.to_string());
    fs::create_dir_all(&directory).map_err(|error| {
        tracing::error!("Could not create property video directory: {error}");
        shared::error::DomainError::Storage("Could not store property video".to_owned())
    })?;

    let file_path = directory.join(format!("{filename}.mp4"));
    fs::write(&file_path, &body).map_err(|error| {
        let _ = fs::remove_file(&file_path);
        tracing::error!("Could not store property video: {error}");
        shared::error::DomainError::Storage("Could not store property video".to_owned())
    })?;

    Ok((
        StatusCode::CREATED,
        Json(UploadedVideo {
            url: format!("/uploads/listings/{listing_id}/{filename}.mp4"),
        }),
    ))
}

pub async fn delete_listing_video(
    State(state): State<AppState>,
    Extension(_admin): Extension<AdminIdentity>,
    Path((listing_id, filename)): Path<(i64, String)>,
) -> Result<StatusCode, ApiError> {
    if listing_id <= 0 || !valid_video_filename(&filename) {
        return Err(shared::error::DomainError::NotFound.into());
    }

    let mut transaction = state.db.begin().await.map_err(|error| {
        tracing::error!("Could not start property video deletion: {error}");
        shared::error::DomainError::Storage("Could not remove property video".to_owned())
    })?;
    let features: Option<String> = sqlx::query_scalar(
        "SELECT features FROM listings WHERE id = $1 AND is_demo = FALSE FOR UPDATE",
    )
    .bind(listing_id)
    .fetch_optional(&mut *transaction)
    .await
    .map_err(|error| {
        tracing::error!("Could not verify property video owner: {error}");
        shared::error::DomainError::Storage("Could not remove property video".to_owned())
    })?;
    let features = features.ok_or(shared::error::DomainError::NotFound)?;
    let stored_url = format!("/uploads/listings/{listing_id}/{filename}");
    let still_referenced = features.split(['\n', '\r', ';', '|']).any(|line| {
        let Some((label, value)) = line.trim().split_once(':') else {
            return false;
        };
        matches!(
            label.trim().to_ascii_lowercase().as_str(),
            "video tour" | "virtual tour"
        ) && value.trim() == stored_url
    });
    if still_referenced {
        return Err(shared::error::DomainError::Conflict.into());
    }
    transaction.commit().await.map_err(|error| {
        tracing::error!("Could not commit property video deletion: {error}");
        shared::error::DomainError::Storage("Could not remove property video".to_owned())
    })?;

    let file_path = match listing_media_file_path(state.upload_dir.as_ref(), listing_id, &filename)
    {
        Some(file_path) => file_path,
        None => {
            let directory = state
                .upload_dir
                .join("listings")
                .join(listing_id.to_string());
            match fs::symlink_metadata(directory) {
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    return Ok(StatusCode::NO_CONTENT);
                }
                Err(error) => {
                    tracing::error!("Could not verify property video directory: {error}");
                    return Err(shared::error::DomainError::Storage(
                        "Could not remove property video".to_owned(),
                    )
                    .into());
                }
                Ok(_) => return Err(shared::error::DomainError::NotFound.into()),
            }
        }
    };
    match fs::remove_file(file_path) {
        Ok(()) => Ok(StatusCode::NO_CONTENT),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(StatusCode::NO_CONTENT),
        Err(error) => {
            tracing::error!("Could not remove unreferenced property video: {error}");
            Err(
                shared::error::DomainError::Storage("Could not remove property video".to_owned())
                    .into(),
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::valid_video_filename;

    #[test]
    fn only_accepts_generated_video_filenames() {
        assert!(valid_video_filename("0123456789abcdef0123456789abcdef.mp4"));
        assert!(!valid_video_filename(
            "../0123456789abcdef0123456789abcdef.mp4"
        ));
        assert!(!valid_video_filename(
            "0123456789ABCDEF0123456789ABCDEF.mp4"
        ));
        assert!(!valid_video_filename(
            "0123456789abcdef0123456789abcdef.mov"
        ));
    }
}
