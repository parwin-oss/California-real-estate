use serde::{Deserialize, Serialize};

use crate::{
    category::Category,
    error::{DomainError, DomainResult},
};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Listing {
    pub id: i64,
    pub mls_number: Option<String>,
    pub slug: String,
    pub title: String,
    pub description: String,
    pub address: String,
    pub city: String,
    pub state: String,
    pub postal_code: String,
    pub category: Category,
    pub price: i64,
    pub bedrooms: i32,
    pub bathrooms: f32,
    pub sqft: i32,
    pub lot_size_sqft: Option<i64>,
    pub year_built: Option<i32>,
    pub features: String,
    pub status: ListingStatus,
    pub cover_image_url: Option<String>,
    #[serde(default)]
    pub latitude: Option<f64>,
    #[serde(default)]
    pub longitude: Option<f64>,
    #[serde(default)]
    pub source_url: Option<String>,
    pub is_featured: bool,
    pub is_demo: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ListingStatus {
    Draft,
    Active,
    Pending,
    Sold,
    Hidden,
    Inactive,
    Withdrawn,
}

impl ListingStatus {
    pub const ALL: [Self; 7] = [
        Self::Draft,
        Self::Active,
        Self::Pending,
        Self::Sold,
        Self::Hidden,
        Self::Inactive,
        Self::Withdrawn,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Active => "active",
            Self::Pending => "pending",
            Self::Sold => "sold",
            Self::Hidden => "hidden",
            Self::Inactive => "inactive",
            Self::Withdrawn => "withdrawn",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "draft" => Some(Self::Draft),
            "active" => Some(Self::Active),
            "pending" => Some(Self::Pending),
            "sold" => Some(Self::Sold),
            "hidden" => Some(Self::Hidden),
            "inactive" => Some(Self::Inactive),
            "withdrawn" => Some(Self::Withdrawn),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CategoryCount {
    pub category: Category,
    pub count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CityCount {
    pub city: String,
    pub count: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct ListingFilter {
    pub q: Option<String>,
    pub category: Option<Category>,
    pub city: Option<String>,
    pub status: Option<String>,
    pub min_price: Option<i64>,
    pub max_price: Option<i64>,
    pub beds: Option<i32>,
    pub min_bath: Option<f32>,
    pub sort: Option<String>,
    pub page: i64,
    pub per_page: i64,
}

impl ListingFilter {
    pub const DEFAULT_PAGE: i64 = 1;
    pub const DEFAULT_PER_PAGE: i64 = 12;
    pub const MAX_PER_PAGE: i64 = 48;

    pub fn normalize(&mut self) {
        self.q = self
            .q
            .take()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());

        self.city = self
            .city
            .take()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());

        self.sort = self
            .sort
            .take()
            .map(|value| value.trim().to_ascii_lowercase())
            .filter(|value| !value.is_empty());

        self.status = self
            .status
            .take()
            .map(|value| value.trim().to_ascii_lowercase())
            .filter(|value| !value.is_empty());

        if self.page < 1 {
            self.page = Self::DEFAULT_PAGE;
        }

        if self.per_page < 1 {
            self.per_page = Self::DEFAULT_PER_PAGE;
        }

        self.per_page = self.per_page.min(Self::MAX_PER_PAGE);
    }

    pub fn validate(&self) -> DomainResult<()> {
        if self.page < 1 {
            return Err(DomainError::Validation(
                "Page must be greater than zero.".into(),
            ));
        }

        if !(1..=Self::MAX_PER_PAGE).contains(&self.per_page) {
            return Err(DomainError::Validation("Invalid page size.".into()));
        }

        if let Some(min) = self.min_price {
            if min < 0 {
                return Err(DomainError::Validation(
                    "Minimum price cannot be negative.".into(),
                ));
            }
        }

        if let Some(max) = self.max_price {
            if max < 0 {
                return Err(DomainError::Validation(
                    "Maximum price cannot be negative.".into(),
                ));
            }
        }

        if self.beds.is_some_and(|beds| beds < 0) {
            return Err(DomainError::Validation(
                "Bedrooms cannot be negative.".into(),
            ));
        }

        if self
            .min_bath
            .is_some_and(|bathrooms| !bathrooms.is_finite() || bathrooms < 0.0)
        {
            return Err(DomainError::Validation(
                "Minimum bathrooms must be a non-negative number.".into(),
            ));
        }

        if self
            .status
            .as_deref()
            .is_some_and(|status| !matches!(status, "all" | "active" | "pending" | "sold"))
        {
            return Err(DomainError::Validation("Invalid listing status.".into()));
        }

        if self
            .sort
            .as_deref()
            .is_some_and(|sort| !matches!(sort, "newest" | "price_asc" | "price_desc"))
        {
            return Err(DomainError::Validation("Invalid sort order.".into()));
        }

        if let (Some(min), Some(max)) = (self.min_price, self.max_price) {
            if min > max {
                return Err(DomainError::Validation(
                    "Minimum price cannot exceed maximum price.".into(),
                ));
            }
        }

        if self.q.as_ref().is_some_and(|value| value.len() > 120) {
            return Err(DomainError::Validation("Search query is too long.".into()));
        }

        if self.city.as_ref().is_some_and(|value| value.len() > 100) {
            return Err(DomainError::Validation("City name is too long.".into()));
        }

        Ok(())
    }

    pub fn offset(&self) -> i64 {
        self.page.saturating_sub(1).saturating_mul(self.per_page)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_pagination() {
        let mut filter = ListingFilter {
            page: 0,
            per_page: 500,
            ..Default::default()
        };

        filter.normalize();

        assert_eq!(filter.page, 1);
        assert_eq!(filter.per_page, 48);
    }

    #[test]
    fn calculates_offset() {
        let filter = ListingFilter {
            page: 3,
            per_page: 12,
            ..Default::default()
        };

        assert_eq!(filter.offset(), 24);
    }

    #[test]
    fn rejects_invalid_price_range() {
        let filter = ListingFilter {
            min_price: Some(500_000),
            max_price: Some(100_000),
            page: 1,
            per_page: 12,
            ..Default::default()
        };

        assert!(filter.validate().is_err());
    }

    #[test]
    fn validates_bedroom_and_sort_filters() {
        let negative_beds = ListingFilter {
            beds: Some(-1),
            ..ListingFilter::default()
        };
        assert!(negative_beds.validate().is_err());

        let invalid_sort = ListingFilter {
            sort: Some("price;drop".to_owned()),
            ..ListingFilter::default()
        };
        assert!(invalid_sort.validate().is_err());

        let valid_sort = ListingFilter {
            sort: Some("price_asc".to_owned()),
            page: 1,
            per_page: 12,
            ..ListingFilter::default()
        };
        assert!(valid_sort.validate().is_ok());

        for min_bath in [-1.0, f32::NAN, f32::INFINITY] {
            let invalid_bath = ListingFilter {
                min_bath: Some(min_bath),
                ..ListingFilter::default()
            };
            assert!(invalid_bath.validate().is_err());
        }
    }

    #[test]
    fn validates_public_listing_status_filter() {
        for status in ["all", "active", "pending", "sold"] {
            let filter = ListingFilter {
                status: Some(status.to_owned()),
                page: 1,
                per_page: 12,
                ..ListingFilter::default()
            };
            assert!(filter.validate().is_ok(), "{status} should be accepted");
        }

        let invalid = ListingFilter {
            status: Some("draft".to_owned()),
            ..ListingFilter::default()
        };
        assert!(invalid.validate().is_err());
    }

    #[test]
    fn parses_listing_status() {
        assert_eq!(ListingStatus::parse("ACTIVE"), Some(ListingStatus::Active));
        assert_eq!(ListingStatus::parse("hidden"), Some(ListingStatus::Hidden));
        assert_eq!(ListingStatus::parse("unknown"), None);
    }
}
