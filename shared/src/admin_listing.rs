use serde::{Deserialize, Serialize};

use crate::{
    category::Category,
    error::{DomainError, DomainResult},
    listing::ListingStatus,
};

fn default_state() -> String {
    "CA".to_owned()
}

fn default_category() -> Category {
    Category::SingleFamily
}

fn default_status() -> ListingStatus {
    ListingStatus::Active
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdminListingInput {
    #[serde(default)]
    pub mls_number: Option<String>,
    #[serde(default)]
    pub slug: String,
    pub title: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub address: String,
    pub city: String,
    #[serde(default = "default_state")]
    pub state: String,
    #[serde(default)]
    pub postal_code: String,
    #[serde(default = "default_category")]
    pub category: Category,
    #[serde(default)]
    pub price: i64,
    #[serde(default)]
    pub bedrooms: i32,
    #[serde(default)]
    pub bathrooms: f32,
    #[serde(default)]
    pub sqft: i32,
    #[serde(default)]
    pub lot_size_sqft: Option<i64>,
    #[serde(default)]
    pub year_built: Option<i32>,
    #[serde(default)]
    pub features: String,
    #[serde(default = "default_status")]
    pub status: ListingStatus,
    #[serde(default)]
    pub cover_image_url: Option<String>,
    #[serde(default)]
    pub is_featured: bool,
}

impl AdminListingInput {
    pub fn validate(mut self) -> DomainResult<Self> {
        self.slug = self.slug.trim().to_ascii_lowercase();
        self.title = self.title.trim().to_owned();
        self.description = self.description.trim().to_owned();
        self.address = self.address.trim().to_owned();
        self.city = self.city.trim().to_owned();
        self.state = self.state.trim().to_owned();
        self.postal_code = self.postal_code.trim().to_owned();
        self.features = self.features.trim().to_owned();

        if !matches!(
            self.status,
            ListingStatus::Active
                | ListingStatus::Sold
                | ListingStatus::Pending
                | ListingStatus::Hidden
        ) {
            return Err(DomainError::Validation(
                "Status must be Active, Sold, Pending, or Hidden".to_owned(),
            ));
        }

        self.mls_number = self
            .mls_number
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty());

        self.cover_image_url = self
            .cover_image_url
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty());

        if self.slug.is_empty() {
            self.slug = self
                .title
                .chars()
                .map(|character| {
                    if character.is_ascii_alphanumeric() {
                        character.to_ascii_lowercase()
                    } else {
                        '-'
                    }
                })
                .collect::<String>()
                .split('-')
                .filter(|part| !part.is_empty())
                .collect::<Vec<_>>()
                .join("-");
            if self.slug.is_empty() {
                let hash = self
                    .title
                    .bytes()
                    .chain(self.city.bytes())
                    .fold(0xcbf29ce484222325_u64, |hash, byte| {
                        (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
                    });
                self.slug = format!("property-{hash:x}");
            }
        }

        if !self.slug.chars().all(|character| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '-'
        }) {
            return Err(DomainError::Validation(
                "Slug may contain only lowercase letters, numbers, and hyphens".to_owned(),
            ));
        }

        if self.slug.len() > 180 {
            return Err(DomainError::Validation("Slug is too long".to_owned()));
        }

        if self.title.is_empty() || self.title.len() > 200 {
            return Err(DomainError::Validation(
                "Title must contain between 1 and 200 characters".to_owned(),
            ));
        }

        if self.address.len() > 300 {
            return Err(DomainError::Validation("Address is too long".to_owned()));
        }

        if self.city.is_empty() || self.city.len() > 120 {
            return Err(DomainError::Validation(
                "City must contain between 1 and 120 characters".to_owned(),
            ));
        }

        if self.state.len() > 80 {
            return Err(DomainError::Validation("State is too long".to_owned()));
        }

        if self.postal_code.len() > 20 {
            return Err(DomainError::Validation(
                "Postal code is too long".to_owned(),
            ));
        }

        if self.description.len() > 20_000 {
            return Err(DomainError::Validation(
                "Description is too long".to_owned(),
            ));
        }

        if self.price < 0 {
            return Err(DomainError::Validation(
                "Price cannot be negative".to_owned(),
            ));
        }

        if self.bedrooms < 0 {
            return Err(DomainError::Validation(
                "Bedrooms cannot be negative".to_owned(),
            ));
        }

        if !self.bathrooms.is_finite() || self.bathrooms < 0.0 {
            return Err(DomainError::Validation(
                "Bathrooms must be a valid non-negative number".to_owned(),
            ));
        }

        if self.sqft < 0 {
            return Err(DomainError::Validation(
                "Square footage cannot be negative".to_owned(),
            ));
        }

        if self.lot_size_sqft.is_some_and(|value| value < 0) {
            return Err(DomainError::Validation(
                "Lot size cannot be negative".to_owned(),
            ));
        }

        if self
            .year_built
            .is_some_and(|year| !(1700..=2200).contains(&year))
        {
            return Err(DomainError::Validation("Year built is invalid".to_owned()));
        }

        if self.features.len() > 50_000 {
            return Err(DomainError::Validation("Features are too long".to_owned()));
        }

        if let Some(mls_number) = &self.mls_number {
            if mls_number.len() > 80 {
                return Err(DomainError::Validation("MLS number is too long".to_owned()));
            }
        }

        if let Some(image_url) = &self.cover_image_url {
            let valid_scheme =
                image_url.starts_with("https://") || image_url.starts_with("http://");
            let valid_upload_path = image_url.starts_with("/uploads/")
                && !image_url.contains("..")
                && !image_url
                    .chars()
                    .any(|character| matches!(character, '?' | '#' | '\\'));

            if (!valid_scheme && !valid_upload_path) || image_url.len() > 2048 {
                return Err(DomainError::Validation(
                    "Cover image must be an HTTP(S) URL or a safe /uploads path".to_owned(),
                ));
            }
        }

        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn title_and_city_are_sufficient_for_a_valid_admin_listing() {
        let input: AdminListingInput = serde_json::from_value(serde_json::json!({
            "title": "New Home",
            "city": "Sacramento"
        }))
        .expect("minimal listing input should deserialize");

        let input = input.validate().expect("minimal listing should validate");
        assert_eq!(input.slug, "new-home");
        assert_eq!(input.state, "CA");
        assert_eq!(input.category, Category::SingleFamily);
        assert_eq!(input.status, ListingStatus::Active);
        assert_eq!(input.price, 0);
        assert!(input.address.is_empty());
    }

    #[test]
    fn non_latin_title_gets_a_nonempty_generated_slug() {
        let input: AdminListingInput = serde_json::from_value(serde_json::json!({
            "title": "新居",
            "city": "Sacramento"
        }))
        .expect("minimal listing input should deserialize");

        let input = input.validate().expect("minimal listing should validate");
        assert!(input.slug.starts_with("property-"));
    }

    #[test]
    fn admin_listing_status_only_accepts_public_or_hidden_states() {
        let input: AdminListingInput = serde_json::from_value(serde_json::json!({
            "title": "New Home",
            "city": "Sacramento",
            "status": "hidden"
        }))
        .expect("hidden listing input should deserialize");
        assert_eq!(
            input
                .validate()
                .expect("hidden status should validate")
                .status,
            ListingStatus::Hidden
        );

        let input: AdminListingInput = serde_json::from_value(serde_json::json!({
            "title": "New Home",
            "city": "Sacramento",
            "status": "draft"
        }))
        .expect("legacy status input should deserialize");
        assert!(input.validate().is_err());
    }
}
