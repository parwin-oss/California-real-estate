use async_trait::async_trait;
use shared::{
    error::{DomainError, DomainResult},
    lead::NewLead,
    listing::{CategoryCount, CityCount, Listing, ListingFilter, ListingStatus},
    listing_image::ListingImage,
    page::Page,
    ports::{LeadRepo, ListingRepo},
    Category,
};
use sqlx::{FromRow, PgPool, Postgres, QueryBuilder, Row};
use std::sync::Arc;
use tracing::error;

pub(crate) const LISTING_COLUMNS: &str = r#"
id,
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
latitude,
longitude,
source_url,
is_featured,
is_demo,
to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS created_at
"#;

#[derive(Debug, FromRow)]
pub(crate) struct ListingRow {
    pub id: i64,
    pub mls_number: Option<String>,
    pub slug: String,
    pub title: String,
    pub description: String,
    pub address: String,
    pub city: String,
    pub state: String,
    pub postal_code: String,
    pub category: String,
    pub price: i64,
    pub bedrooms: i32,
    pub bathrooms: f32,
    pub sqft: i32,
    pub lot_size_sqft: Option<i64>,
    pub year_built: Option<i32>,
    pub features: String,
    pub status: String,
    pub cover_image_url: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub source_url: Option<String>,
    pub is_featured: bool,
    pub is_demo: bool,
    pub created_at: String,
}

#[derive(Debug, FromRow)]
struct ListingImageRow {
    id: i64,
    path: String,
    thumbnail_path: String,
    room: String,
    caption: String,
    width: i32,
    height: i32,
    position: i32,
    is_cover: bool,
}

impl TryFrom<ListingRow> for Listing {
    type Error = DomainError;

    fn try_from(row: ListingRow) -> Result<Self, Self::Error> {
        let category = Category::parse(&row.category)
            .ok_or_else(|| DomainError::Storage("Unknown listing category in database".into()))?;

        let status = ListingStatus::parse(&row.status)
            .ok_or_else(|| DomainError::Storage("Unknown listing status in database".into()))?;

        Ok(Self {
            id: row.id,
            mls_number: row.mls_number,
            slug: row.slug,
            title: row.title,
            description: row.description,
            address: row.address,
            city: row.city,
            state: row.state,
            postal_code: row.postal_code,
            category,
            price: row.price,
            bedrooms: row.bedrooms,
            bathrooms: row.bathrooms,
            sqft: row.sqft,
            lot_size_sqft: row.lot_size_sqft,
            year_built: row.year_built,
            features: row.features,
            status,
            cover_image_url: row.cover_image_url,
            latitude: row.latitude,
            longitude: row.longitude,
            source_url: row.source_url,
            is_featured: row.is_featured,
            is_demo: row.is_demo,
            created_at: row.created_at,
        })
    }
}

fn storage_error(error: sqlx::Error) -> DomainError {
    error!("Database operation failed: {error}");
    DomainError::Storage("Database operation failed".into())
}

fn escape_like(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

fn append_listing_filters(query: &mut QueryBuilder<'_, Postgres>, filter: &ListingFilter) {
    match filter.status.as_deref() {
        Some("all") => {
            query.push(" AND status IN ('active', 'pending', 'sold')");
        }
        Some(status @ ("active" | "pending" | "sold")) => {
            query.push(" AND status = ");
            query.push_bind(status.to_owned());
        }
        _ => {
            query.push(" AND status = 'active'");
        }
    };

    if let Some(search) = filter.q.as_deref() {
        let search = format!("%{}%", escape_like(search));

        query.push(
            " AND (
title ILIKE ",
        );
        query.push_bind(search.clone());
        query.push(
            " ESCAPE '\\'
OR address ILIKE ",
        );
        query.push_bind(search.clone());
        query.push(
            " ESCAPE '\\'
OR city ILIKE ",
        );
        query.push_bind(search.clone());
        query.push(
            " ESCAPE '\\'
OR state ILIKE ",
        );
        query.push_bind(search.clone());
        query.push(
            " ESCAPE '\\'
OR postal_code ILIKE ",
        );
        query.push_bind(search);
        query.push(" ESCAPE '\\'");
        let county_search = filter
            .q
            .as_deref()
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase();
        if county_search.contains("sacramento county") {
            query.push(
                " OR lower(city) IN ('sacramento', 'elk grove', 'folsom', 'antelope', 'rancho cordova')",
            );
        }
        if county_search.contains("placer county") {
            query.push(" OR lower(city) IN ('roseville', 'lincoln', 'rocklin')");
        }
        query.push(" )");
    }

    if let Some(category) = filter.category {
        if category == Category::SingleFamily {
            query.push(
                " AND lower(category) IN ('single-family', 'houses', 'house', 'single family')",
            );
        } else {
            query.push(" AND category = ");
            query.push_bind(category.as_str());
        }
    }

    if let Some(city) = filter.city.as_deref() {
        query.push(" AND city ILIKE ");
        query.push_bind(format!("%{}%", escape_like(city)));
        query.push(" ESCAPE '\\'");
    }

    if let Some(min_price) = filter.min_price {
        query.push(" AND price >= ");
        query.push_bind(min_price);
    }

    if let Some(max_price) = filter.max_price {
        query.push(" AND price <= ");
        query.push_bind(max_price);
    }

    if let Some(beds) = filter.beds {
        query.push(" AND bedrooms >= ");
        query.push_bind(beds);
    }

    if let Some(min_bath) = filter.min_bath {
        query.push(" AND bathrooms >= ");
        query.push_bind(min_bath);
    }
}

#[derive(Clone)]
pub struct PgListingRepo {
    pool: PgPool,
    rapidapi: Option<Arc<crate::rapidapi::RapidApiListings>>,
}

impl PgListingRepo {
    pub fn new(pool: PgPool) -> Self {
        Self {
            pool,
            rapidapi: None,
        }
    }

    pub fn with_rapidapi(mut self, rapidapi: Option<crate::rapidapi::RapidApiListings>) -> Self {
        self.rapidapi = rapidapi.map(Arc::new);
        self
    }
}

#[async_trait]
impl ListingRepo for PgListingRepo {
    async fn search(&self, filter: &ListingFilter) -> DomainResult<Page<Listing>> {
        let live_listings = if let Some(rapidapi) = &self.rapidapi {
            if filter
                .status
                .as_deref()
                .is_none_or(|status| status == "active" || status == "all")
            {
                match rapidapi.search(filter).await {
                    Ok(listings) => listings,
                    Err(error) => {
                        tracing::warn!("RapidAPI listing search failed; serving database listings only: {error}");
                        Vec::new()
                    }
                }
            } else {
                Vec::new()
            }
        } else {
            Vec::new()
        };
        let live_total = live_listings.len() as i64;
        let page_offset = filter.offset().max(0) as usize;
        let live_start = page_offset.min(live_listings.len());
        let live_end = page_offset
            .saturating_add(filter.per_page as usize)
            .min(live_listings.len());
        let mut items = live_listings
            .into_iter()
            .skip(live_start)
            .take(live_end.saturating_sub(live_start))
            .collect::<Vec<_>>();
        let database_offset = page_offset.saturating_sub(live_total as usize) as i64;
        let database_limit = filter.per_page.saturating_sub(items.len() as i64);

        let public_visibility = r#"
 AND (
     listings.is_demo = FALSE
     OR NOT EXISTS (
         SELECT 1 FROM listings AS real_listings
         WHERE real_listings.status = 'active' AND real_listings.is_demo = FALSE
     )
 )
"#;
        let mut count_query =
            QueryBuilder::<Postgres>::new("SELECT COUNT(*) FROM listings WHERE TRUE");
        count_query.push(public_visibility);

        append_listing_filters(&mut count_query, filter);

        let total: i64 = count_query
            .build_query_scalar()
            .fetch_one(&self.pool)
            .await
            .map_err(storage_error)?;

        let mut query = QueryBuilder::<Postgres>::new("SELECT ");

        query.push(LISTING_COLUMNS);
        query.push(" FROM listings WHERE TRUE");
        query.push(public_visibility);

        append_listing_filters(&mut query, filter);

        match filter.sort.as_deref() {
            Some("price_asc") => query.push(" ORDER BY price ASC, id DESC LIMIT "),
            Some("price_desc") => query.push(" ORDER BY price DESC, id DESC LIMIT "),
            _ => query.push(" ORDER BY is_featured DESC, created_at DESC, id DESC LIMIT "),
        };
        query.push_bind(database_limit);
        query.push(" OFFSET ");
        query.push_bind(database_offset);

        let rows: Vec<ListingRow> = query
            .build_query_as()
            .fetch_all(&self.pool)
            .await
            .map_err(storage_error)?;

        items.extend(
            rows.into_iter()
                .map(Listing::try_from)
                .collect::<DomainResult<Vec<_>>>()?,
        );

        Ok(Page::new(
            items,
            total + live_total,
            filter.page,
            filter.per_page,
        ))
    }

    async fn find_by_id(&self, id: i64) -> DomainResult<Option<Listing>> {
        let sql = format!(
            "SELECT {LISTING_COLUMNS}
FROM listings
WHERE id = $1 AND status IN ('active', 'pending', 'sold')
  AND (
      is_demo = FALSE
      OR NOT EXISTS (
          SELECT 1 FROM listings AS real_listings
          WHERE real_listings.status = 'active' AND real_listings.is_demo = FALSE
      )
  )
LIMIT 1"
        );

        let row = sqlx::query_as::<_, ListingRow>(&sql)
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(storage_error)?;

        row.map(Listing::try_from).transpose()
    }

    async fn find_by_slug(&self, slug: &str) -> DomainResult<Option<Listing>> {
        let sql = format!(
            "SELECT {LISTING_COLUMNS}
FROM listings
WHERE slug = $1
  AND (
      (status IN ('active', 'pending') AND (
          is_demo = FALSE
          OR NOT EXISTS (
              SELECT 1 FROM listings AS real_listings
              WHERE real_listings.status = 'active' AND real_listings.is_demo = FALSE
          )
      ))
      OR (status = 'sold' AND is_demo = FALSE)
  )
LIMIT 1"
        );

        let row = sqlx::query_as::<_, ListingRow>(&sql)
            .bind(slug)
            .fetch_optional(&self.pool)
            .await
            .map_err(storage_error)?;

        row.map(Listing::try_from).transpose()
    }

    async fn recently_sold(&self) -> DomainResult<Vec<Listing>> {
        let sql = format!(
            "SELECT {LISTING_COLUMNS}
FROM listings
WHERE status = 'sold' AND is_demo = FALSE
ORDER BY updated_at DESC, id DESC
LIMIT 3"
        );
        let rows = sqlx::query_as::<_, ListingRow>(&sql)
            .fetch_all(&self.pool)
            .await
            .map_err(storage_error)?;

        rows.into_iter().map(Listing::try_from).collect()
    }

    async fn images_by_listing_id(&self, id: i64) -> DomainResult<Vec<ListingImage>> {
        let rows = sqlx::query_as::<_, ListingImageRow>(
            r#"
SELECT images.id,
       images.path,
       images.thumbnail_path,
       images.room,
       images.caption,
       images.width,
       images.height,
       images.position,
       images.is_cover
FROM listing_images AS images
INNER JOIN listings ON listings.id = images.listing_id
WHERE images.listing_id = $1
  AND (
      (listings.status IN ('active', 'pending') AND (
          listings.is_demo = FALSE
          OR NOT EXISTS (
              SELECT 1 FROM listings AS real_listings
              WHERE real_listings.status = 'active' AND real_listings.is_demo = FALSE
          )
      ))
      OR (listings.status = 'sold' AND listings.is_demo = FALSE)
  )
ORDER BY images.position, images.id
"#,
        )
        .bind(id)
        .fetch_all(&self.pool)
        .await
        .map_err(storage_error)?;
        Ok(rows
            .into_iter()
            .map(|row| ListingImage {
                id: row.id,
                path: row.path,
                thumbnail_path: row.thumbnail_path,
                room: row.room,
                caption: row.caption,
                width: row.width,
                height: row.height,
                position: row.position,
                is_cover: row.is_cover,
            })
            .collect())
    }

    async fn category_counts(&self) -> DomainResult<Vec<CategoryCount>> {
        let rows = sqlx::query_as::<_, (String, i64)>(
            "
SELECT category, COUNT(*)::BIGINT
FROM listings
WHERE status = 'active'
  AND (
      is_demo = FALSE
      OR NOT EXISTS (
          SELECT 1 FROM listings AS real_listings
          WHERE real_listings.status = 'active' AND real_listings.is_demo = FALSE
      )
  )
GROUP BY category
ORDER BY category
",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(storage_error)?;

        rows.into_iter()
            .map(|(value, count)| {
                let category = Category::parse(&value).ok_or_else(|| {
                    DomainError::Storage("Unknown listing category in database".into())
                })?;

                Ok(CategoryCount { category, count })
            })
            .collect()
    }

    async fn city_counts(&self) -> DomainResult<Vec<CityCount>> {
        let rows = sqlx::query_as::<_, (String, i64)>(
            "
SELECT city, COUNT(*)::BIGINT
FROM listings
WHERE status = 'active'
  AND (
      is_demo = FALSE
      OR NOT EXISTS (
          SELECT 1 FROM listings AS real_listings
          WHERE real_listings.status = 'active' AND real_listings.is_demo = FALSE
      )
  )
GROUP BY city
ORDER BY city
",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(storage_error)?;

        Ok(rows
            .into_iter()
            .map(|(city, count)| CityCount { city, count })
            .collect())
    }
}

#[derive(Clone)]
pub struct PgLeadRepo {
    pool: PgPool,
}

impl PgLeadRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl LeadRepo for PgLeadRepo {
    async fn insert(&self, lead: NewLead) -> DomainResult<()> {
        let mut transaction = self.pool.begin().await.map_err(storage_error)?;
        let row = sqlx::query(
            "
INSERT INTO leads (name, email, phone, message, listing_id, intent, consent_given, consent_text)
VALUES ($1, NULLIF($2, ''), $3, $4, $5, $6, $7, $8)
RETURNING id
",
        )
        .bind(lead.name)
        .bind(lead.email)
        .bind(lead.phone)
        .bind(lead.message)
        .bind(lead.listing_id)
        .bind(lead.intent)
        .bind(lead.consent_given)
        .bind(lead.consent_text)
        .fetch_one(&mut *transaction)
        .await
        .map_err(storage_error)?;

        let lead_id: i64 = row.try_get("id").map_err(storage_error)?;
        sqlx::query("INSERT INTO lead_email_outbox (lead_id) VALUES ($1)")
            .bind(lead_id)
            .execute(&mut *transaction)
            .await
            .map_err(storage_error)?;

        transaction.commit().await.map_err(storage_error)?;
        Ok(())
    }
}
