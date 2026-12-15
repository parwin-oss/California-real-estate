use async_trait::async_trait;
use shared::{
    error::{DomainError, DomainResult},
    ports::TestimonialRepo,
    testimonial::Testimonial,
};
use sqlx::{FromRow, PgPool};
use tracing::error;

#[derive(Debug, FromRow)]
struct TestimonialRow {
    id: i64,
    name: String,
    city: Option<String>,
    text: String,
    rating: Option<i32>,
    source: Option<String>,
    source_url: Option<String>,
}

#[derive(Clone)]
pub struct PgTestimonialRepo {
    pool: PgPool,
}

impl PgTestimonialRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl TestimonialRepo for PgTestimonialRepo {
    async fn list_public(&self) -> DomainResult<Vec<Testimonial>> {
        let rows = sqlx::query_as::<_, TestimonialRow>(
            r#"
            SELECT id, name, city, text, rating, source, source_url
            FROM testimonials
            WHERE approved = TRUE AND consent_given = TRUE
            ORDER BY created_at DESC, id DESC
            "#,
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|error| {
            error!("Could not retrieve public testimonials: {error}");
            DomainError::Storage("Could not retrieve testimonials".to_owned())
        })?;

        Ok(rows
            .into_iter()
            .map(|row| Testimonial {
                id: row.id,
                name: row.name,
                city: row.city,
                text: row.text,
                rating: row.rating,
                source: row.source,
                source_url: row.source_url,
            })
            .collect())
    }
}
