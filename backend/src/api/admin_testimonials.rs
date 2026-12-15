use crate::{auth::session::AdminIdentity, errors::ApiError, state::AppState};
use axum::{
    extract::{Extension, Path, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Serialize, FromRow)]
pub struct AdminTestimonial {
    pub id: i64,
    pub name: String,
    pub city: Option<String>,
    pub text: String,
    pub rating: Option<i32>,
    pub source: Option<String>,
    pub source_url: Option<String>,
    pub consent_given: bool,
    pub approved: bool,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct TestimonialInput {
    pub name: String,
    pub city: Option<String>,
    pub text: String,
    pub rating: Option<i32>,
    pub source: Option<String>,
    pub source_url: Option<String>,
    pub consent_given: bool,
    pub approved: bool,
}

impl TestimonialInput {
    fn validated(mut self) -> Result<Self, shared::DomainError> {
        self.name = self.name.trim().to_owned();
        self.text = self.text.trim().to_owned();
        self.city = clean_optional(self.city);
        self.source = clean_optional(self.source);
        self.source_url = clean_optional(self.source_url);

        if self.name.is_empty() || self.name.chars().count() > 120 {
            return Err(shared::DomainError::Validation(
                "Name is required and must be at most 120 characters".to_owned(),
            ));
        }
        if self.text.is_empty() || self.text.chars().count() > 5000 {
            return Err(shared::DomainError::Validation(
                "Testimonial text is required and must be at most 5000 characters".to_owned(),
            ));
        }
        if self
            .city
            .as_ref()
            .is_some_and(|value| value.chars().count() > 120)
            || self
                .source
                .as_ref()
                .is_some_and(|value| value.chars().count() > 80)
            || self
                .source_url
                .as_ref()
                .is_some_and(|value| value.chars().count() > 2048)
        {
            return Err(shared::DomainError::Validation(
                "Optional testimonial fields exceed their allowed length".to_owned(),
            ));
        }
        if self.rating.is_some_and(|rating| !(1..=5).contains(&rating)) {
            return Err(shared::DomainError::Validation(
                "Rating must be between 1 and 5".to_owned(),
            ));
        }
        if self
            .source_url
            .as_deref()
            .is_some_and(|url| !valid_source_url(url))
        {
            return Err(shared::DomainError::Validation(
                "Source URL must be an absolute HTTP or HTTPS URL".to_owned(),
            ));
        }

        Ok(self)
    }
}

fn clean_optional(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

fn valid_source_url(url: &str) -> bool {
    let Some(rest) = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
    else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    !host.is_empty()
        && !host.starts_with('.')
        && !host.contains('@')
        && !url.chars().any(char::is_whitespace)
        && !url.chars().any(char::is_control)
}

const ADMIN_SELECT: &str = r#"
    SELECT id, name, city, text, rating, source, source_url,
           consent_given, approved,
           to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS created_at
    FROM testimonials
"#;

pub async fn list_admin_testimonials(
    State(state): State<AppState>,
    Extension(_admin): Extension<AdminIdentity>,
) -> Result<Json<Vec<AdminTestimonial>>, ApiError> {
    let rows = sqlx::query_as::<_, AdminTestimonial>(&format!(
        "{ADMIN_SELECT} ORDER BY created_at DESC, id DESC"
    ))
    .fetch_all(&state.db)
    .await
    .map_err(|error| {
        tracing::error!("Could not retrieve admin testimonials: {error}");
        shared::DomainError::Storage("Could not retrieve testimonials".to_owned())
    })?;

    Ok(Json(rows))
}

pub async fn create_admin_testimonial(
    State(state): State<AppState>,
    Extension(_admin): Extension<AdminIdentity>,
    Json(input): Json<TestimonialInput>,
) -> Result<(StatusCode, Json<AdminTestimonial>), ApiError> {
    let input = input.validated()?;
    let row = sqlx::query_as::<_, AdminTestimonial>(
        r#"
        INSERT INTO testimonials (name, city, text, rating, source, source_url, consent_given, approved)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        RETURNING id, name, city, text, rating, source, source_url,
                  consent_given, approved,
                  to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS created_at
        "#,
    )
    .bind(input.name)
    .bind(input.city)
    .bind(input.text)
    .bind(input.rating)
    .bind(input.source)
    .bind(input.source_url)
    .bind(input.consent_given)
    .bind(input.approved)
    .fetch_one(&state.db)
    .await
    .map_err(|error| {
        tracing::error!("Could not create testimonial: {error}");
        shared::DomainError::Storage("Could not save testimonial".to_owned())
    })?;

    Ok((StatusCode::CREATED, Json(row)))
}

pub async fn update_admin_testimonial(
    State(state): State<AppState>,
    Extension(_admin): Extension<AdminIdentity>,
    Path(id): Path<i64>,
    Json(input): Json<TestimonialInput>,
) -> Result<Json<AdminTestimonial>, ApiError> {
    if id <= 0 {
        return Err(shared::DomainError::NotFound.into());
    }
    let input = input.validated()?;
    let row = sqlx::query_as::<_, AdminTestimonial>(
        r#"
        UPDATE testimonials
        SET name = $2, city = $3, text = $4, rating = $5, source = $6,
            source_url = $7, consent_given = $8, approved = $9
        WHERE id = $1
        RETURNING id, name, city, text, rating, source, source_url,
                  consent_given, approved,
                  to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"') AS created_at
        "#,
    )
    .bind(id)
    .bind(input.name)
    .bind(input.city)
    .bind(input.text)
    .bind(input.rating)
    .bind(input.source)
    .bind(input.source_url)
    .bind(input.consent_given)
    .bind(input.approved)
    .fetch_optional(&state.db)
    .await
    .map_err(|error| {
        tracing::error!("Could not update testimonial: {error}");
        shared::DomainError::Storage("Could not update testimonial".to_owned())
    })?
    .ok_or(shared::DomainError::NotFound)?;

    Ok(Json(row))
}

pub async fn delete_admin_testimonial(
    State(state): State<AppState>,
    Extension(_admin): Extension<AdminIdentity>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    if id <= 0 {
        return Err(shared::DomainError::NotFound.into());
    }
    let deleted = sqlx::query("DELETE FROM testimonials WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await
        .map_err(|error| {
            tracing::error!("Could not delete testimonial: {error}");
            shared::DomainError::Storage("Could not delete testimonial".to_owned())
        })?;

    if deleted.rows_affected() == 0 {
        return Err(shared::DomainError::NotFound.into());
    }
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_input() -> TestimonialInput {
        TestimonialInput {
            name: " Client ".to_owned(),
            city: Some(" Sacramento ".to_owned()),
            text: " Helpful guidance through the process. ".to_owned(),
            rating: Some(5),
            source: Some(" Direct ".to_owned()),
            source_url: Some("https://example.com/story".to_owned()),
            consent_given: true,
            approved: true,
        }
    }

    #[test]
    fn input_trims_optional_fields() {
        let input = valid_input().validated().unwrap();

        assert_eq!(input.name, "Client");
        assert_eq!(input.city.as_deref(), Some("Sacramento"));
        assert_eq!(input.source.as_deref(), Some("Direct"));
    }

    #[test]
    fn input_rejects_invalid_rating() {
        let mut input = valid_input();
        input.rating = Some(6);

        assert!(input.validated().is_err());
    }

    #[test]
    fn input_rejects_non_http_source_url() {
        let mut input = valid_input();
        input.source_url = Some("javascript:alert(1)".to_owned());

        assert!(input.validated().is_err());
    }
}
