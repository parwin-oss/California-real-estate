use async_trait::async_trait;

use crate::{
    admin_listing::AdminListingInput,
    error::DomainResult,
    lead::NewLead,
    listing::{CategoryCount, CityCount, Listing, ListingFilter},
    listing_image::ListingImage,
    page::Page,
    testimonial::Testimonial,
};

#[async_trait]
pub trait ListingRepo: Send + Sync {
    async fn search(&self, filter: &ListingFilter) -> DomainResult<Page<Listing>>;

    async fn find_by_id(&self, id: i64) -> DomainResult<Option<Listing>>;

    async fn find_by_slug(&self, slug: &str) -> DomainResult<Option<Listing>>;

    async fn recently_sold(&self) -> DomainResult<Vec<Listing>>;

    async fn images_by_listing_id(&self, id: i64) -> DomainResult<Vec<ListingImage>>;

    async fn category_counts(&self) -> DomainResult<Vec<CategoryCount>>;

    async fn city_counts(&self) -> DomainResult<Vec<CityCount>>;
}

#[async_trait]
pub trait LeadRepo: Send + Sync {
    async fn insert(&self, lead: NewLead) -> DomainResult<()>;
}

#[async_trait]
pub trait TestimonialRepo: Send + Sync {
    async fn list_public(&self) -> DomainResult<Vec<Testimonial>>;
}

#[async_trait]
pub trait AdminListingRepo: Send + Sync {
    async fn list_all(&self, page: i64, per_page: i64) -> DomainResult<Page<Listing>>;

    async fn create(&self, input: AdminListingInput) -> DomainResult<Listing>;

    async fn update(&self, id: i64, input: AdminListingInput) -> DomainResult<Option<Listing>>;

    async fn delete(&self, id: i64) -> DomainResult<bool>;
}
