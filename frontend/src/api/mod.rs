pub use shared::{
    lead::NewLead,
    listing::{Listing, ListingFilter},
    page::Page,
};

pub const LISTINGS_ENDPOINT: &str = "/api/v1/listings";
pub const LEADS_ENDPOINT: &str = "/api/v1/leads";

pub fn listing_endpoint(id: i64) -> String {
    format!("{LISTINGS_ENDPOINT}/{id}")
}
