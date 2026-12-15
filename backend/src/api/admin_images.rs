use std::{
    fs,
    io::Cursor,
    path::{Path as FilePath, PathBuf},
    sync::OnceLock,
};

use super::upload_paths::stored_listing_image_file_path;
use axum::{
    body::Bytes,
    extract::{Extension, Multipart, Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    Json,
};
use image::{imageops::FilterType, ImageFormat, ImageReader};
use rand::{rngs::OsRng, RngCore};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use tokio::sync::Semaphore;

use crate::{auth::session::AdminIdentity, errors::ApiError, state::AppState};

pub const MAX_IMAGE_BYTES: usize = 15 * 1024 * 1024;
const MAX_IMAGE_SIDE: u32 = 8_000;
const MAX_IMAGE_PIXELS: u64 = 16_000_000;
const MAX_IMAGES_PER_LISTING: i64 = 40;

static IMAGE_PROCESSING: OnceLock<Semaphore> = OnceLock::new();

#[derive(Debug, Deserialize)]
pub struct UploadImageQuery {
    pub original_name: Option<String>,
    pub room: Option<String>,
    pub caption: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ReorderImagesInput {
    pub image_ids: Vec<i64>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateImageInput {
    pub room: String,
    pub caption: String,
}

#[derive(Debug, Serialize, FromRow)]
pub struct AdminListingImage {
    pub id: i64,
    pub listing_id: i64,
    pub path: String,
    pub thumbnail_path: String,
    pub original_name: String,
    pub room: String,
    pub caption: String,
    pub width: i32,
    pub height: i32,
    pub position: i32,
    pub is_cover: bool,
}

struct ProcessedImage {
    path: String,
    thumbnail_path: String,
    file_path: PathBuf,
    thumbnail_file_path: PathBuf,
    width: u32,
    height: u32,
    persisted: bool,
}

impl Drop for ProcessedImage {
    fn drop(&mut self) {
        if self.persisted {
            return;
        }
        for path in [&self.file_path, &self.thumbnail_file_path] {
            if let Err(error) = fs::remove_file(path) {
                if error.kind() != std::io::ErrorKind::NotFound {
                    tracing::warn!("Could not remove unreferenced listing image: {error}");
                }
            }
        }
    }
}

fn validation_error() -> ApiError {
    shared::error::DomainError::Validation(
        "Upload a valid JPEG, PNG, or WebP image no larger than 15 MB.".to_owned(),
    )
    .into()
}

fn safe_original_name(value: Option<String>) -> String {
    value
        .and_then(|name| {
            FilePath::new(&name)
                .file_name()
                .and_then(|name| name.to_str())
                .map(str::to_owned)
        })
        .unwrap_or_default()
        .chars()
        .filter(|character| !character.is_control())
        .take(255)
        .collect()
}

fn random_name() -> String {
    let mut bytes = [0_u8; 16];
    OsRng.fill_bytes(&mut bytes);
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn encode_webp(
    image: image::DynamicImage,
    path: &FilePath,
) -> Result<(Vec<u8>, u32, u32), ApiError> {
    let resized = image.resize(1600, 1600, FilterType::Lanczos3);
    let width = resized.width();
    let height = resized.height();
    let mut bytes = Cursor::new(Vec::new());
    resized
        .write_to(&mut bytes, ImageFormat::WebP)
        .map_err(|_| validation_error())?;
    let bytes = bytes.into_inner();
    fs::write(path, &bytes).map_err(|error| {
        let _ = fs::remove_file(path);
        tracing::error!("Could not store listing image: {error}");
        ApiError::from(shared::error::DomainError::Storage(
            "Could not store listing image".to_owned(),
        ))
    })?;
    Ok((bytes, width, height))
}

fn process_image(
    listing_id: i64,
    data: &[u8],
    upload_root: &FilePath,
) -> Result<ProcessedImage, ApiError> {
    if data.is_empty() || data.len() > MAX_IMAGE_BYTES {
        return Err(validation_error());
    }

    let reader = ImageReader::new(Cursor::new(data))
        .with_guessed_format()
        .map_err(|_| validation_error())?;
    let format = reader.format().ok_or_else(validation_error)?;
    if !matches!(
        format,
        ImageFormat::Jpeg | ImageFormat::Png | ImageFormat::WebP
    ) {
        return Err(validation_error());
    }

    let (width, height) = reader.into_dimensions().map_err(|_| validation_error())?;
    if width == 0
        || height == 0
        || width > MAX_IMAGE_SIDE
        || height > MAX_IMAGE_SIDE
        || u64::from(width) * u64::from(height) > MAX_IMAGE_PIXELS
    {
        return Err(validation_error());
    }
    let image =
        image::load_from_memory_with_format(data, format).map_err(|_| validation_error())?;

    let directory = upload_root.join("listings").join(listing_id.to_string());
    fs::create_dir_all(&directory).map_err(|error| {
        tracing::error!("Could not create listing image directory: {error}");
        ApiError::from(shared::error::DomainError::Storage(
            "Could not store listing image".to_owned(),
        ))
    })?;

    let name = random_name();
    let full_file_path = directory.join(format!("{name}.webp"));
    let thumbnail_file_path = directory.join(format!("{name}-thumb.webp"));
    let (full_bytes, width, height) = encode_webp(image, &full_file_path)?;
    let thumbnail = image::load_from_memory(&full_bytes)
        .map_err(|_| {
            let _ = fs::remove_file(&full_file_path);
            validation_error()
        })?
        .resize(480, 480, FilterType::Lanczos3);
    let mut thumbnail_bytes = Cursor::new(Vec::new());
    if thumbnail
        .write_to(&mut thumbnail_bytes, ImageFormat::WebP)
        .is_err()
    {
        let _ = fs::remove_file(&full_file_path);
        return Err(validation_error());
    }
    fs::write(&thumbnail_file_path, thumbnail_bytes.into_inner()).map_err(|error| {
        let _ = fs::remove_file(&full_file_path);
        let _ = fs::remove_file(&thumbnail_file_path);
        tracing::error!("Could not store listing image thumbnail: {error}");
        ApiError::from(shared::error::DomainError::Storage(
            "Could not store listing image".to_owned(),
        ))
    })?;

    Ok(ProcessedImage {
        path: format!("/uploads/listings/{listing_id}/{name}.webp"),
        thumbnail_path: format!("/uploads/listings/{listing_id}/{name}-thumb.webp"),
        file_path: full_file_path,
        thumbnail_file_path,
        width,
        height,
        persisted: false,
    })
}

async fn ensure_listing_exists(state: &AppState, listing_id: i64) -> Result<(), ApiError> {
    if listing_id <= 0 {
        return Err(shared::error::DomainError::NotFound.into());
    }
    let exists: bool = sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM listings WHERE id = $1)")
        .bind(listing_id)
        .fetch_one(&state.db)
        .await
        .map_err(|error| {
            tracing::error!("Could not verify property for image upload: {error}");
            shared::error::DomainError::Storage("Could not verify property".to_owned())
        })?;
    if !exists {
        return Err(shared::error::DomainError::NotFound.into());
    }
    Ok(())
}

pub async fn list_listing_images(
    State(state): State<AppState>,
    Extension(_admin): Extension<AdminIdentity>,
    Path(listing_id): Path<i64>,
) -> Result<Json<Vec<AdminListingImage>>, ApiError> {
    ensure_listing_exists(&state, listing_id).await?;
    let images = sqlx::query_as::<_, AdminListingImage>(
        r#"
SELECT id, listing_id, path, thumbnail_path, original_name, room, caption,
       width, height, position, is_cover
FROM listing_images
WHERE listing_id = $1
ORDER BY position, id
"#,
    )
    .bind(listing_id)
    .fetch_all(&state.db)
    .await
    .map_err(|error| {
        tracing::error!("Could not list property images: {error}");
        shared::error::DomainError::Storage("Could not list property images".to_owned())
    })?;
    Ok(Json(images))
}

pub async fn upload_admin_image(
    State(state): State<AppState>,
    Extension(admin): Extension<AdminIdentity>,
    mut multipart: Multipart,
) -> Result<(StatusCode, Json<AdminListingImage>), ApiError> {
    let mut listing_id = None;
    let mut upload = None;
    while let Some(field) = multipart.next_field().await.map_err(|error| {
        tracing::warn!("Rejected malformed multipart listing image upload: {error}");
        validation_error()
    })? {
        let field_name = field.name().map(str::to_owned).unwrap_or_default();
        match field_name.as_str() {
            "listing_id" => {
                if listing_id.is_some() {
                    return Err(validation_error());
                }
                let value = field.text().await.map_err(|_| validation_error())?;
                listing_id = Some(value.parse::<i64>().map_err(|_| validation_error())?);
            }
            "file" => {
                if upload.is_some() {
                    return Err(validation_error());
                }
                let name = field.file_name().map(str::to_owned);
                let content_type = field.content_type().map(str::to_owned);
                let bytes = field.bytes().await.map_err(|_| validation_error())?;
                if bytes.is_empty() || bytes.len() > MAX_IMAGE_BYTES {
                    return Err(validation_error());
                }
                upload = Some((name, content_type, bytes));
            }
            _ => return Err(validation_error()),
        }
    }

    let listing_id = listing_id.ok_or_else(validation_error)?;
    let (original_name, content_type, body) = upload.ok_or_else(validation_error)?;
    let mut headers = HeaderMap::new();
    if let Some(content_type) = content_type {
        headers.insert(
            header::CONTENT_TYPE,
            content_type.parse().map_err(|_| validation_error())?,
        );
    }
    upload_listing_image(
        State(state),
        Extension(admin),
        Path(listing_id),
        Query(UploadImageQuery {
            original_name,
            room: Some("other".to_owned()),
            caption: None,
        }),
        headers,
        body,
    )
    .await
}

pub async fn upload_listing_image(
    State(state): State<AppState>,
    Extension(_admin): Extension<AdminIdentity>,
    Path(listing_id): Path<i64>,
    Query(query): Query<UploadImageQuery>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<(StatusCode, Json<AdminListingImage>), ApiError> {
    ensure_listing_exists(&state, listing_id).await?;
    if body.len() > MAX_IMAGE_BYTES {
        return Err(validation_error());
    }
    let content_type = headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();

    let permit = IMAGE_PROCESSING
        .get_or_init(|| Semaphore::new(2))
        .acquire()
        .await
        .map_err(|_| {
            shared::error::DomainError::Storage("Image processing is unavailable".to_owned())
        })?;
    let bytes = body.to_vec();
    let upload_root = state.upload_dir.as_ref().clone();
    let mut processed =
        tokio::task::spawn_blocking(move || process_image(listing_id, &bytes, &upload_root))
            .await
            .map_err(|error| {
                tracing::error!("Listing image processing task failed: {error}");
                shared::error::DomainError::Storage("Image processing failed".to_owned())
            })??;
    drop(permit);

    let detected_type = match ImageReader::new(Cursor::new(&body))
        .with_guessed_format()
        .ok()
        .and_then(|reader| reader.format())
    {
        Some(ImageFormat::Jpeg) => "image/jpeg",
        Some(ImageFormat::Png) => "image/png",
        Some(ImageFormat::WebP) => "image/webp",
        _ => {
            return Err(validation_error());
        }
    };
    if !content_type.is_empty() && content_type != detected_type {
        return Err(validation_error());
    }

    let mut transaction = state.db.begin().await.map_err(|error| {
        tracing::error!("Could not start listing image transaction: {error}");
        shared::error::DomainError::Storage("Could not save listing image".to_owned())
    })?;
    sqlx::query("SELECT id FROM listings WHERE id = $1 FOR UPDATE")
        .bind(listing_id)
        .fetch_optional(&mut *transaction)
        .await
        .map_err(|error| {
            tracing::error!("Could not lock property for image update: {error}");
            shared::error::DomainError::Storage("Could not save listing image".to_owned())
        })?
        .ok_or(shared::error::DomainError::NotFound)?;
    let count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM listing_images WHERE listing_id = $1")
            .bind(listing_id)
            .fetch_one(&mut *transaction)
            .await
            .map_err(|error| {
                tracing::error!("Could not count property images: {error}");
                shared::error::DomainError::Storage("Could not save listing image".to_owned())
            })?;
    if count >= MAX_IMAGES_PER_LISTING {
        return Err(shared::error::DomainError::Validation(
            "A property can have at most 40 photos".into(),
        )
        .into());
    }

    let is_cover = count == 0;
    let original_name = safe_original_name(query.original_name);
    let room = query.room.as_deref().unwrap_or("other");
    if !matches!(
        room,
        "exterior"
            | "living_room"
            | "kitchen"
            | "dining"
            | "bedroom"
            | "bathroom"
            | "backyard"
            | "pool"
            | "garage"
            | "view"
            | "floor_plan"
            | "other"
    ) {
        return Err(shared::error::DomainError::Validation("Invalid room type".to_owned()).into());
    }
    let caption = query.caption.unwrap_or_default().trim().to_owned();
    if caption.len() > 500 || caption.chars().any(char::is_control) {
        return Err(shared::error::DomainError::Validation(
            "Caption must be 500 characters or fewer".to_owned(),
        )
        .into());
    }
    let image = sqlx::query_as::<_, AdminListingImage>(
        r#"
INSERT INTO listing_images (
    listing_id, path, thumbnail_path, original_name, room, caption, content_type,
    width, height, position, is_cover
)
VALUES (
    $1, $2, $3, $4, $5, $6, 'image/webp', $7, $8, $9, $10
)
RETURNING id, listing_id, path, thumbnail_path, original_name, room, caption,
          width, height, position, is_cover
"#,
    )
    .bind(listing_id)
    .bind(&processed.path)
    .bind(&processed.thumbnail_path)
    .bind(original_name)
    .bind(room)
    .bind(caption)
    .bind(i32::try_from(processed.width).unwrap_or(i32::MAX))
    .bind(i32::try_from(processed.height).unwrap_or(i32::MAX))
    .bind(i32::try_from(count).unwrap_or(i32::MAX))
    .bind(is_cover)
    .fetch_one(&mut *transaction)
    .await
    .map_err(|error| {
        tracing::error!("Could not save listing image metadata: {error}");
        shared::error::DomainError::Storage("Could not save listing image".to_owned())
    })?;

    if is_cover {
        sqlx::query("UPDATE listings SET cover_image_url = $1, updated_at = NOW() WHERE id = $2")
            .bind(&processed.path)
            .bind(listing_id)
            .execute(&mut *transaction)
            .await
            .map_err(|error| {
                tracing::error!("Could not set first listing image as cover: {error}");
                shared::error::DomainError::Storage("Could not save listing image".to_owned())
            })?;
    }
    transaction.commit().await.map_err(|error| {
        tracing::error!("Could not commit listing image: {error}");
        shared::error::DomainError::Storage("Could not save listing image".to_owned())
    })?;

    processed.persisted = true;
    Ok((StatusCode::CREATED, Json(image)))
}

pub async fn update_listing_image(
    State(state): State<AppState>,
    Extension(_admin): Extension<AdminIdentity>,
    Path((listing_id, image_id)): Path<(i64, i64)>,
    Json(input): Json<UpdateImageInput>,
) -> Result<StatusCode, ApiError> {
    if listing_id <= 0
        || image_id <= 0
        || !matches!(
            input.room.as_str(),
            "exterior"
                | "living_room"
                | "kitchen"
                | "dining"
                | "bedroom"
                | "bathroom"
                | "backyard"
                | "pool"
                | "garage"
                | "view"
                | "floor_plan"
                | "other"
        )
        || input.caption.len() > 500
        || input.caption.chars().any(char::is_control)
    {
        return Err(shared::error::DomainError::Validation(
            "Invalid image room or caption".to_owned(),
        )
        .into());
    }
    let result = sqlx::query(
        "UPDATE listing_images SET room = $1, caption = $2 WHERE id = $3 AND listing_id = $4",
    )
    .bind(input.room)
    .bind(input.caption.trim())
    .bind(image_id)
    .bind(listing_id)
    .execute(&state.db)
    .await
    .map_err(|error| {
        tracing::error!("Could not update listing image details: {error}");
        shared::error::DomainError::Storage("Could not update listing image".to_owned())
    })?;
    if result.rows_affected() == 0 {
        return Err(shared::error::DomainError::NotFound.into());
    }
    Ok(StatusCode::NO_CONTENT)
}

pub async fn set_cover_image(
    State(state): State<AppState>,
    Extension(_admin): Extension<AdminIdentity>,
    Path((listing_id, image_id)): Path<(i64, i64)>,
) -> Result<StatusCode, ApiError> {
    if listing_id <= 0 || image_id <= 0 {
        return Err(shared::error::DomainError::NotFound.into());
    }
    let mut transaction = state.db.begin().await.map_err(|error| {
        tracing::error!("Could not start cover image transaction: {error}");
        shared::error::DomainError::Storage("Could not update cover image".to_owned())
    })?;
    sqlx::query("SELECT id FROM listings WHERE id = $1 FOR UPDATE")
        .bind(listing_id)
        .fetch_optional(&mut *transaction)
        .await
        .map_err(|error| {
            tracing::error!("Could not lock listing to update cover image: {error}");
            shared::error::DomainError::Storage("Could not update cover image".to_owned())
        })?
        .ok_or(shared::error::DomainError::NotFound)?;
    let path: String =
        sqlx::query_scalar("SELECT path FROM listing_images WHERE id = $1 AND listing_id = $2")
            .bind(image_id)
            .bind(listing_id)
            .fetch_optional(&mut *transaction)
            .await
            .map_err(|error| {
                tracing::error!("Could not find cover image: {error}");
                shared::error::DomainError::Storage("Could not update cover image".to_owned())
            })?
            .ok_or(shared::error::DomainError::NotFound)?;
    sqlx::query("UPDATE listing_images SET is_cover = FALSE WHERE listing_id = $1")
        .bind(listing_id)
        .execute(&mut *transaction)
        .await
        .map_err(|error| {
            tracing::error!("Could not clear previous cover image: {error}");
            shared::error::DomainError::Storage("Could not update cover image".to_owned())
        })?;
    sqlx::query("UPDATE listing_images SET is_cover = TRUE WHERE id = $1")
        .bind(image_id)
        .execute(&mut *transaction)
        .await
        .map_err(|error| {
            tracing::error!("Could not set cover image: {error}");
            shared::error::DomainError::Storage("Could not update cover image".to_owned())
        })?;
    sqlx::query("UPDATE listings SET cover_image_url = $1, updated_at = NOW() WHERE id = $2")
        .bind(path)
        .bind(listing_id)
        .execute(&mut *transaction)
        .await
        .map_err(|error| {
            tracing::error!("Could not update listing cover URL: {error}");
            shared::error::DomainError::Storage("Could not update cover image".to_owned())
        })?;
    transaction.commit().await.map_err(|error| {
        tracing::error!("Could not commit cover image update: {error}");
        shared::error::DomainError::Storage("Could not update cover image".to_owned())
    })?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn reorder_listing_images(
    State(state): State<AppState>,
    Extension(_admin): Extension<AdminIdentity>,
    Path(listing_id): Path<i64>,
    Json(input): Json<ReorderImagesInput>,
) -> Result<StatusCode, ApiError> {
    if listing_id <= 0 || input.image_ids.len() > MAX_IMAGES_PER_LISTING as usize {
        return Err(shared::error::DomainError::Validation("Invalid image order".into()).into());
    }
    let unique: std::collections::HashSet<_> = input.image_ids.iter().copied().collect();
    if unique.len() != input.image_ids.len() || input.image_ids.iter().any(|id| *id <= 0) {
        return Err(shared::error::DomainError::Validation("Invalid image order".into()).into());
    }
    let mut transaction = state.db.begin().await.map_err(|error| {
        tracing::error!("Could not start image order transaction: {error}");
        shared::error::DomainError::Storage("Could not reorder listing images".to_owned())
    })?;
    sqlx::query("SELECT id FROM listings WHERE id = $1 FOR UPDATE")
        .bind(listing_id)
        .fetch_optional(&mut *transaction)
        .await
        .map_err(|error| {
            tracing::error!("Could not lock listing for image order: {error}");
            shared::error::DomainError::Storage("Could not reorder listing images".to_owned())
        })?
        .ok_or(shared::error::DomainError::NotFound)?;
    let current_ids: Vec<i64> = sqlx::query_scalar(
        "SELECT id FROM listing_images WHERE listing_id = $1 ORDER BY position, id",
    )
    .bind(listing_id)
    .fetch_all(&mut *transaction)
    .await
    .map_err(|error| {
        tracing::error!("Could not read listing images for reorder: {error}");
        shared::error::DomainError::Storage("Could not reorder listing images".to_owned())
    })?;
    if current_ids.len() != input.image_ids.len() || unique != current_ids.into_iter().collect() {
        return Err(shared::error::DomainError::Validation(
            "Image order must include each property photo exactly once".into(),
        )
        .into());
    }
    for (position, image_id) in input.image_ids.iter().enumerate() {
        sqlx::query("UPDATE listing_images SET position = $1 WHERE id = $2 AND listing_id = $3")
            .bind(i32::try_from(position).unwrap_or(i32::MAX))
            .bind(image_id)
            .bind(listing_id)
            .execute(&mut *transaction)
            .await
            .map_err(|error| {
                tracing::error!("Could not reorder listing image: {error}");
                shared::error::DomainError::Storage("Could not reorder listing images".to_owned())
            })?;
    }
    transaction.commit().await.map_err(|error| {
        tracing::error!("Could not commit listing image order: {error}");
        shared::error::DomainError::Storage("Could not reorder listing images".to_owned())
    })?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn delete_listing_image(
    State(state): State<AppState>,
    Extension(_admin): Extension<AdminIdentity>,
    Path((listing_id, image_id)): Path<(i64, i64)>,
) -> Result<StatusCode, ApiError> {
    if listing_id <= 0 || image_id <= 0 {
        return Err(shared::error::DomainError::NotFound.into());
    }
    let mut transaction = state.db.begin().await.map_err(|error| {
        tracing::error!("Could not start image deletion transaction: {error}");
        shared::error::DomainError::Storage("Could not delete listing image".to_owned())
    })?;
    sqlx::query("SELECT id FROM listings WHERE id = $1 FOR UPDATE")
        .bind(listing_id)
        .fetch_optional(&mut *transaction)
        .await
        .map_err(|error| {
            tracing::error!("Could not lock listing for image deletion: {error}");
            shared::error::DomainError::Storage("Could not delete listing image".to_owned())
        })?
        .ok_or(shared::error::DomainError::NotFound)?;
    let image: Option<(String, String, bool)> = sqlx::query_as(
        "DELETE FROM listing_images WHERE id = $1 AND listing_id = $2 RETURNING path, thumbnail_path, is_cover",
    )
    .bind(image_id)
    .bind(listing_id)
    .fetch_optional(&mut *transaction)
    .await
    .map_err(|error| {
        tracing::error!("Could not delete listing image: {error}");
        shared::error::DomainError::Storage("Could not delete listing image".to_owned())
    })?;
    let (path, thumbnail_path, was_cover) = image.ok_or(shared::error::DomainError::NotFound)?;

    if was_cover {
        let next_cover: Option<(i64, String)> = sqlx::query_as(
            "SELECT id, path FROM listing_images WHERE listing_id = $1 ORDER BY position, id LIMIT 1",
        )
        .bind(listing_id)
        .fetch_optional(&mut *transaction)
        .await
        .map_err(|error| {
            tracing::error!("Could not select replacement cover image: {error}");
            shared::error::DomainError::Storage("Could not delete listing image".to_owned())
        })?;
        if let Some((next_id, next_path)) = next_cover {
            sqlx::query("UPDATE listing_images SET is_cover = TRUE WHERE id = $1")
                .bind(next_id)
                .execute(&mut *transaction)
                .await
                .map_err(|error| {
                    tracing::error!("Could not select replacement cover image: {error}");
                    shared::error::DomainError::Storage("Could not delete listing image".to_owned())
                })?;
            sqlx::query(
                "UPDATE listings SET cover_image_url = $1, updated_at = NOW() WHERE id = $2",
            )
            .bind(next_path)
            .bind(listing_id)
            .execute(&mut *transaction)
            .await
            .map_err(|error| {
                tracing::error!("Could not update replacement cover URL: {error}");
                shared::error::DomainError::Storage("Could not delete listing image".to_owned())
            })?;
        } else {
            sqlx::query(
                "UPDATE listings SET cover_image_url = NULL, updated_at = NOW() WHERE id = $1",
            )
            .bind(listing_id)
            .execute(&mut *transaction)
            .await
            .map_err(|error| {
                tracing::error!("Could not clear deleted cover URL: {error}");
                shared::error::DomainError::Storage("Could not delete listing image".to_owned())
            })?;
        }
    }
    transaction.commit().await.map_err(|error| {
        tracing::error!("Could not commit listing image deletion: {error}");
        shared::error::DomainError::Storage("Could not delete listing image".to_owned())
    })?;
    for path in [path, thumbnail_path] {
        let Some(file_path) =
            stored_listing_image_file_path(state.upload_dir.as_ref(), listing_id, &path)
        else {
            tracing::warn!("Skipped deleting a listing image with an invalid stored path");
            continue;
        };
        if let Err(error) = fs::remove_file(file_path) {
            if error.kind() != std::io::ErrorKind::NotFound {
                tracing::warn!("Could not remove listing image file: {error}");
            }
        }
    }
    Ok(StatusCode::NO_CONTENT)
}
