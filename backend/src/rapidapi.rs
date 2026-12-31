use std::{
    collections::HashMap,
    env,
    sync::Arc,
    time::{Duration, Instant},
};

use reqwest::{Client, Url};
use serde_json::{json, Value};
use shared::{
    listing::{Listing, ListingFilter, ListingStatus},
    Category,
};
use tokio::sync::Mutex;

const CACHE_TTL: Duration = Duration::from_secs(30 * 60);
const MAX_CACHE_ENTRIES: usize = 100;

#[derive(Debug, thiserror::Error)]
pub enum RapidApiConfigError {
    #[error("RAPIDAPI_KEY, RAPIDAPI_HOST, and RAPIDAPI_SEARCH_URL must be configured together")]
    PartialConfiguration,
    #[error("RAPIDAPI_SEARCH_URL must be a valid HTTP(S) URL")]
    InvalidSearchUrl,
}

struct CachedListings {
    fetched_at: Instant,
    listings: Arc<Vec<Listing>>,
}

pub struct RapidApiListings {
    client: Client,
    api_key: String,
    host: String,
    search_url: Url,
    cache: Mutex<HashMap<String, CachedListings>>,
}

impl RapidApiListings {
    pub fn from_env() -> Result<Option<Self>, RapidApiConfigError> {
        let api_key = env::var("RAPIDAPI_KEY")
            .ok()
            .filter(|value| !value.trim().is_empty());
        let host = env::var("RAPIDAPI_HOST")
            .ok()
            .filter(|value| !value.trim().is_empty());
        let search_url = env::var("RAPIDAPI_SEARCH_URL")
            .ok()
            .filter(|value| !value.trim().is_empty());

        match (api_key, host, search_url) {
            (None, None, None) => Ok(None),
            (Some(api_key), Some(host), Some(search_url)) => {
                let search_url = Url::parse(search_url.trim())
                    .ok()
                    .filter(|url| matches!(url.scheme(), "http" | "https"))
                    .ok_or(RapidApiConfigError::InvalidSearchUrl)?;
                let client = Client::builder()
                    .timeout(Duration::from_secs(12))
                    .build()
                    .map_err(|_| RapidApiConfigError::InvalidSearchUrl)?;
                Ok(Some(Self {
                    client,
                    api_key: api_key.trim().to_owned(),
                    host: host.trim().to_owned(),
                    search_url,
                    cache: Mutex::new(HashMap::new()),
                }))
            }
            _ => Err(RapidApiConfigError::PartialConfiguration),
        }
    }

    pub async fn search(&self, filter: &ListingFilter) -> Result<Vec<Listing>, String> {
        let location = filter
            .city
            .as_deref()
            .or(filter.q.as_deref())
            .unwrap_or("California")
            .trim();
        let cache_key = location.to_ascii_lowercase();

        let mut cache = self.cache.lock().await;
        if let Some(entry) = cache.get(&cache_key) {
            if entry.fetched_at.elapsed() < CACHE_TTL {
                return Ok(filter_listings(&entry.listings, filter));
            }
        }

        let response = self
            .client
            .post(self.search_url.clone())
            .header("X-RapidAPI-Key", &self.api_key)
            .header("X-RapidAPI-Host", &self.host)
            .json(&json!({
                "location": location,
                "page": 1,
                "status_type": "ForSale",
            }))
            .send()
            .await
            .map_err(|error| format!("request failed: {error}"))?
            .error_for_status()
            .map_err(|error| format!("provider returned an unsuccessful status: {error}"))?;

        let payload = response
            .json::<Value>()
            .await
            .map_err(|error| format!("provider returned invalid JSON: {error}"))?;
        let listings = parse_listings(&payload);

        cache.retain(|_, entry| entry.fetched_at.elapsed() < CACHE_TTL);
        if cache.len() >= MAX_CACHE_ENTRIES {
            if let Some(oldest_key) = cache
                .iter()
                .min_by_key(|(_, entry)| entry.fetched_at)
                .map(|(key, _)| key.clone())
            {
                cache.remove(&oldest_key);
            }
        }
        let listings = Arc::new(listings);
        cache.insert(
            cache_key,
            CachedListings {
                fetched_at: Instant::now(),
                listings: listings.clone(),
            },
        );

        Ok(filter_listings(&listings, filter))
    }
}

fn filter_listings(listings: &[Listing], filter: &ListingFilter) -> Vec<Listing> {
    let query = filter
        .q
        .as_deref()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    let city = filter
        .city
        .as_deref()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();

    let mut matches = listings
        .iter()
        .filter(|listing| {
            let searchable = format!(
                "{} {} {} {} {}",
                listing.title, listing.address, listing.city, listing.state, listing.postal_code
            )
            .to_ascii_lowercase();
            (query.is_empty()
                || searchable.contains(&query)
                || (query.contains("sacramento county")
                    && [
                        "sacramento",
                        "elk grove",
                        "folsom",
                        "antelope",
                        "rancho cordova",
                    ]
                    .contains(&listing.city.to_ascii_lowercase().as_str()))
                || (query.contains("placer county")
                    && ["roseville", "lincoln", "rocklin"]
                        .contains(&listing.city.to_ascii_lowercase().as_str())))
                && (city.is_empty() || listing.city.to_ascii_lowercase().contains(&city))
                && filter
                    .category
                    .is_none_or(|category| listing.category == category)
                && filter
                    .min_price
                    .is_none_or(|minimum| listing.price >= minimum)
                && filter
                    .max_price
                    .is_none_or(|maximum| listing.price <= maximum)
                && filter
                    .beds
                    .is_none_or(|minimum| listing.bedrooms >= minimum)
                && filter
                    .min_bath
                    .is_none_or(|minimum| listing.bathrooms >= minimum)
        })
        .cloned()
        .collect::<Vec<_>>();

    match filter.sort.as_deref() {
        Some("price_asc") => matches.sort_by_key(|listing| listing.price),
        Some("price_desc") => matches.sort_by(|left, right| right.price.cmp(&left.price)),
        _ => {}
    }
    matches
}

fn parse_listings(payload: &Value) -> Vec<Listing> {
    find_results(payload)
        .into_iter()
        .flatten()
        .filter_map(parse_listing)
        .collect()
}

fn find_results(value: &Value) -> Option<&Vec<Value>> {
    if let Some(results) = value.as_array() {
        return Some(results);
    }

    if let Some(object) = value.as_object() {
        for key in ["results", "props", "listings", "searchResults"] {
            if let Some(results) = object.get(key).and_then(Value::as_array) {
                return Some(results);
            }
        }
        for key in ["data", "results", "searchResults"] {
            if let Some(nested) = object.get(key) {
                if let Some(results) = find_results(nested) {
                    return Some(results);
                }
            }
        }
    }
    None
}

fn parse_listing(value: &Value) -> Option<Listing> {
    let property = value.get("property").unwrap_or(value);
    let status_text = string_property(property, &["statusType", "status", "listingStatus"])
        .unwrap_or_default()
        .to_ascii_lowercase()
        .replace([' ', '-'], "_");
    if matches!(
        status_text.as_str(),
        "pending" | "sold" | "off_market" | "not_for_sale" | "inactive"
    ) {
        return None;
    }

    let address_value = property.get("address");
    let address = string_property(property, &["streetAddress", "street", "address"])
        .or_else(|| {
            address_value.and_then(|value| string_property(value, &["streetAddress", "street"]))
        })
        .unwrap_or_default();
    let city = string_property(property, &["city"])
        .or_else(|| address_value.and_then(|value| string_property(value, &["city"])))
        .unwrap_or_else(|| "California".to_owned());
    let state = string_property(property, &["state", "stateAbbreviation"])
        .or_else(|| {
            address_value.and_then(|value| string_property(value, &["state", "stateAbbreviation"]))
        })
        .unwrap_or_else(|| "CA".to_owned());
    let postal_code = string_property(property, &["zipcode", "zipCode", "postalCode"])
        .or_else(|| {
            address_value
                .and_then(|value| string_property(value, &["zipcode", "zipCode", "postalCode"]))
        })
        .unwrap_or_default();

    let source_id = string_property(property, &["zpid", "propertyId", "id"])?;
    let source_number = number_property(property, &["price"])?;
    let price = source_number.round().clamp(0.0, i64::MAX as f64) as i64;
    let category_text = string_property(property, &["propertyType", "homeType", "type"])
        .unwrap_or_default()
        .replace('_', "-");
    let category = match category_text.to_ascii_lowercase().as_str() {
        "apartment" | "apartments" | "multi-family" | "multifamily" => Category::MultiFamily,
        _ => Category::parse(&category_text).unwrap_or(Category::SingleFamily),
    };
    let latitude = number_property(property, &["latitude"]).or_else(|| {
        property
            .get("latLong")
            .and_then(|value| number_property(value, &["latitude"]))
    });
    let longitude = number_property(property, &["longitude"]).or_else(|| {
        property
            .get("latLong")
            .and_then(|value| number_property(value, &["longitude"]))
    });
    let cover_image_url = string_property(property, &["imgSrc", "imageUrl", "image"])
        .or_else(|| {
            property
                .get("carouselPhotos")
                .or_else(|| property.get("photos"))
                .and_then(Value::as_array)
                .and_then(|images| {
                    images.iter().find_map(|image| {
                        image
                            .as_str()
                            .map(str::to_owned)
                            .or_else(|| string_property(image, &["url", "imgSrc"]))
                    })
                })
        })
        .filter(|url| url.starts_with("https://"));
    let source_url = string_property(property, &["detailUrl", "url"]).and_then(zillow_url);
    let slug_id = source_id
        .chars()
        .filter(|character| character.is_ascii_alphanumeric())
        .collect::<String>();
    let safe_slug_id = if slug_id.is_empty() {
        stable_numeric_id(&source_id).unsigned_abs().to_string()
    } else {
        slug_id
    };

    Some(Listing {
        id: -(stable_numeric_id(&source_id).unsigned_abs().max(1) as i64),
        mls_number: None,
        slug: format!("rapidapi-{safe_slug_id}"),
        title: if address.is_empty() {
            format!("{} real estate listing", city)
        } else {
            address.clone()
        },
        description: String::new(),
        address,
        city,
        state,
        postal_code,
        category,
        price,
        bedrooms: number_property(property, &["bedrooms", "beds"])
            .unwrap_or_default()
            .round()
            .clamp(0.0, i32::MAX as f64) as i32,
        bathrooms: number_property(property, &["bathrooms", "baths"]).unwrap_or_default() as f32,
        sqft: number_property(property, &["livingArea", "sqft"])
            .unwrap_or_default()
            .round()
            .clamp(0.0, i32::MAX as f64) as i32,
        lot_size_sqft: number_property(property, &["lotAreaValue"])
            .map(|value| value.round().clamp(0.0, i64::MAX as f64) as i64),
        year_built: number_property(property, &["yearBuilt"])
            .map(|value| value.round().clamp(0.0, i32::MAX as f64) as i32),
        features: String::new(),
        status: ListingStatus::Active,
        cover_image_url,
        latitude,
        longitude,
        source_url,
        is_featured: false,
        is_demo: false,
        created_at: String::new(),
    })
}

fn string_property(value: &Value, keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|key| {
        let candidate = value.get(*key)?;
        candidate
            .as_str()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .or_else(|| candidate.as_i64().map(|value| value.to_string()))
    })
}

fn number_property(value: &Value, keys: &[&str]) -> Option<f64> {
    keys.iter().find_map(|key| {
        let candidate = value.get(*key)?;
        candidate
            .as_f64()
            .or_else(|| candidate.get("value").and_then(Value::as_f64))
            .or_else(|| {
                candidate
                    .get("value")
                    .and_then(Value::as_str)
                    .and_then(parse_number)
            })
            .or_else(|| candidate.as_str().and_then(parse_number))
    })
}

fn parse_number(value: &str) -> Option<f64> {
    value.replace(['$', ','], "").parse::<f64>().ok()
}

fn stable_numeric_id(value: &str) -> i64 {
    let hash = value.bytes().fold(0xcbf29ce484222325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
    });
    (hash & i64::MAX as u64) as i64
}

fn zillow_url(value: String) -> Option<String> {
    let candidate = if value.starts_with('/') {
        format!("https://www.zillow.com{value}")
    } else {
        value
    };
    let url = Url::parse(&candidate).ok()?;
    let host = url.host_str()?;
    (url.scheme() == "https" && (host == "zillow.com" || host.ends_with(".zillow.com")))
        .then(|| url.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_provider_results_to_active_listings() {
        let payload = json!({
            "data": {
                "results": [{
                    "property": {
                        "zpid": "12345",
                        "address": {
                            "streetAddress": "123 Main St",
                            "city": "Sacramento",
                            "state": "CA",
                            "zipcode": "95814"
                        },
                        "price": 650000,
                        "bedrooms": 3,
                        "bathrooms": 2.5,
                        "imgSrc": "https://images.example/home.jpg",
                        "latLong": {"latitude": 38.58, "longitude": -121.49},
                        "detailUrl": "/homedetails/example"
                    }
                }]
            }
        });

        let listings = parse_listings(&payload);

        assert_eq!(listings.len(), 1);
        let listing = &listings[0];
        assert_eq!(listing.status, ListingStatus::Active);
        assert_eq!(listing.price, 650_000);
        assert_eq!(listing.bathrooms, 2.5);
        assert_eq!(listing.latitude, Some(38.58));
        assert_eq!(listing.longitude, Some(-121.49));
        assert_eq!(
            listing.source_url.as_deref(),
            Some("https://www.zillow.com/homedetails/example")
        );
        assert!(filter_listings(
            &listings,
            &ListingFilter {
                min_bath: Some(3.0),
                ..ListingFilter::default()
            }
        )
        .is_empty());
    }

    #[test]
    fn excludes_known_non_active_statuses() {
        let payload = json!({
            "results": [{
                "zpid": "12345",
                "address": "123 Main St",
                "price": 650000,
                "statusType": "SOLD"
            }]
        });

        assert!(parse_listings(&payload).is_empty());
    }
}
