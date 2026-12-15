use async_trait::async_trait;
use shared::{
    admin_listing::AdminListingInput,
    error::{DomainError, DomainResult},
    listing::Listing,
    page::Page,
    ports::AdminListingRepo,
};
use sqlx::{PgPool, Postgres, Transaction};
use tracing::error;

use crate::repos::{ListingRow, LISTING_COLUMNS};

#[derive(Clone)]
pub struct PgAdminListingRepo {
    pool: PgPool,
}

impl PgAdminListingRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn database_error(error: sqlx::Error) -> DomainError {
    if let sqlx::Error::Database(ref db_error) = error {
        if db_error.code().as_deref() == Some("23505") {
            return DomainError::Conflict;
        }
    }

    error!("Admin listing database operation failed: {error}");
    DomainError::Storage("Database operation failed".into())
}

fn validate_pagination(page: i64, per_page: i64) -> (i64, i64) {
    let page = page.max(1);
    let per_page = per_page.clamp(1, 100);
    (page, per_page)
}

async fn unique_generated_slug(
    transaction: &mut Transaction<'_, Postgres>,
    base_slug: &str,
    excluded_listing_id: Option<i64>,
) -> DomainResult<String> {
    for suffix in 1..=10_000 {
        let slug = if suffix == 1 {
            base_slug.to_owned()
        } else {
            let ending = format!("-{suffix}");
            let base_length = 180 - ending.len();
            let base = base_slug.trim_end_matches('-');
            format!("{}{ending}", &base[..base.len().min(base_length)])
        };
        let exists: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM listings WHERE slug = $1 AND ($2::BIGINT IS NULL OR id <> $2))",
        )
        .bind(&slug)
        .bind(excluded_listing_id)
        .fetch_one(&mut **transaction)
        .await
        .map_err(database_error)?;

        if !exists {
            return Ok(slug);
        }
    }

    Err(DomainError::Conflict)
}

#[async_trait]
impl AdminListingRepo for PgAdminListingRepo {
    async fn list_all(&self, page: i64, per_page: i64) -> DomainResult<Page<Listing>> {
        let (page, per_page) = validate_pagination(page, per_page);
        let offset = (page - 1).saturating_mul(per_page);

        let total: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM listings")
            .fetch_one(&self.pool)
            .await
            .map_err(database_error)?;

        let sql = format!(
            "
SELECT {LISTING_COLUMNS}
FROM listings
ORDER BY created_at DESC, id DESC
LIMIT $1 OFFSET $2
"
        );

        let rows = sqlx::query_as::<_, ListingRow>(&sql)
            .bind(per_page)
            .bind(offset)
            .fetch_all(&self.pool)
            .await
            .map_err(database_error)?;

        let items = rows
            .into_iter()
            .map(Listing::try_from)
            .collect::<DomainResult<Vec<_>>>()?;

        Ok(Page::new(items, total, page, per_page))
    }

    async fn create(&self, input: AdminListingInput) -> DomainResult<Listing> {
        let generate_slug = input.slug.trim().is_empty();
        let input = input.validate()?;
        let mut transaction = self.pool.begin().await.map_err(database_error)?;
        sqlx::query("SELECT pg_advisory_xact_lock(726391569)")
            .execute(&mut *transaction)
            .await
            .map_err(database_error)?;
        let mut input = input;
        if generate_slug {
            input.slug = unique_generated_slug(&mut transaction, &input.slug, None).await?;
        }

        let sql = format!(
            "
INSERT INTO listings (
mls_number,
slug,
title,
description,
address,
city,
state,
postal_code,
category,
price,
bedrooms,
bathrooms,
sqft,
lot_size_sqft,
year_built,
features,
status,
cover_image_url,
is_featured,
is_demo
)
VALUES (
$1, $2, $3, $4, $5, $6, $7, $8, $9,
$10, $11, $12, $13, $14, $15, $16, $17, $18, $19, FALSE
)
RETURNING {LISTING_COLUMNS}
"
        );

        let row = sqlx::query_as::<_, ListingRow>(&sql)
            .bind(input.mls_number)
            .bind(input.slug)
            .bind(input.title)
            .bind(input.description)
            .bind(input.address)
            .bind(input.city)
            .bind(input.state)
            .bind(input.postal_code)
            .bind(input.category.as_str())
            .bind(input.price)
            .bind(input.bedrooms)
            .bind(input.bathrooms)
            .bind(input.sqft)
            .bind(input.lot_size_sqft)
            .bind(input.year_built)
            .bind(input.features)
            .bind(input.status.as_str())
            .bind(input.cover_image_url)
            .bind(input.is_featured)
            .fetch_one(&mut *transaction)
            .await
            .map_err(database_error)?;

        let listing = Listing::try_from(row)?;
        transaction.commit().await.map_err(database_error)?;
        Ok(listing)
    }

    async fn update(&self, id: i64, input: AdminListingInput) -> DomainResult<Option<Listing>> {
        let generate_slug = input.slug.trim().is_empty();
        let input = input.validate()?;
        let mut transaction = self.pool.begin().await.map_err(database_error)?;
        sqlx::query("SELECT pg_advisory_xact_lock(726391569)")
            .execute(&mut *transaction)
            .await
            .map_err(database_error)?;
        let mut input = input;
        if generate_slug {
            input.slug = unique_generated_slug(&mut transaction, &input.slug, Some(id)).await?;
        }

        let sql = format!(
            "
UPDATE listings
SET
mls_number = $1,
slug = $2,
title = $3,
description = $4,
address = $5,
city = $6,
state = $7,
postal_code = $8,
category = $9,
price = $10,
bedrooms = $11,
bathrooms = $12,
sqft = $13,
lot_size_sqft = $14,
year_built = $15,
features = $16,
status = $17,
cover_image_url = $18,
is_featured = $19,
updated_at = NOW()
WHERE id = $20 AND is_demo = FALSE
RETURNING {LISTING_COLUMNS}
"
        );

        let row = sqlx::query_as::<_, ListingRow>(&sql)
            .bind(input.mls_number)
            .bind(input.slug)
            .bind(input.title)
            .bind(input.description)
            .bind(input.address)
            .bind(input.city)
            .bind(input.state)
            .bind(input.postal_code)
            .bind(input.category.as_str())
            .bind(input.price)
            .bind(input.bedrooms)
            .bind(input.bathrooms)
            .bind(input.sqft)
            .bind(input.lot_size_sqft)
            .bind(input.year_built)
            .bind(input.features)
            .bind(input.status.as_str())
            .bind(input.cover_image_url)
            .bind(input.is_featured)
            .bind(id)
            .fetch_optional(&mut *transaction)
            .await
            .map_err(database_error)?;

        let listing = row.map(Listing::try_from).transpose()?;
        transaction.commit().await.map_err(database_error)?;
        Ok(listing)
    }

    async fn delete(&self, id: i64) -> DomainResult<bool> {
        let result = sqlx::query(
            "
DELETE FROM listings
WHERE id = $1 AND is_demo = FALSE
",
        )
        .bind(id)
        .execute(&self.pool)
        .await
        .map_err(database_error)?;

        Ok(result.rows_affected() == 1)
    }
}
