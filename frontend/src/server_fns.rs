use leptos::prelude::*;
use shared::{
    listing::{CategoryCount, CityCount, Listing, ListingFilter},
    listing_image::ListingImage,
    page::Page,
    testimonial::Testimonial,
};

#[cfg(feature = "ssr")]
use shared::{
    lead::NewLead,
    ports::{LeadRepo, ListingRepo},
};
#[cfg(feature = "ssr")]
use std::{
    collections::{HashMap, VecDeque},
    net::IpAddr,
    sync::{Arc, Mutex, OnceLock},
    time::{Duration, Instant},
};

#[cfg(feature = "ssr")]
type RateLimitMap = HashMap<(&'static str, IpAddr), RateLimitBucket>;

#[cfg(feature = "ssr")]
struct RateLimitBucket {
    requests: VecDeque<Instant>,
    window: Duration,
}

#[cfg(feature = "ssr")]
struct RateLimitState {
    buckets: RateLimitMap,
    last_cleanup: Instant,
}

#[cfg(feature = "ssr")]
static RATE_LIMITS: OnceLock<Mutex<RateLimitState>> = OnceLock::new();

#[cfg(feature = "ssr")]
const MAX_RATE_LIMIT_BUCKETS: usize = 100_000;

#[cfg(feature = "ssr")]
const RATE_LIMIT_CLEANUP_INTERVAL: Duration = Duration::from_secs(60);

#[cfg(feature = "ssr")]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RateLimitError {
    Exceeded,
    Unavailable,
}

#[cfg(feature = "ssr")]
pub fn check_rate_limit(
    bucket: &'static str,
    ip: IpAddr,
    max_requests: usize,
    window: Duration,
) -> Result<(), RateLimitError> {
    let now = Instant::now();
    let limits = RATE_LIMITS.get_or_init(|| {
        Mutex::new(RateLimitState {
            buckets: HashMap::new(),
            last_cleanup: now,
        })
    });
    let mut limits = limits.lock().map_err(|_| RateLimitError::Unavailable)?;
    let mut cleaned = false;
    if now.duration_since(limits.last_cleanup) >= RATE_LIMIT_CLEANUP_INTERVAL {
        limits.buckets.retain(|_, bucket| {
            bucket
                .requests
                .retain(|request| now.duration_since(*request) < bucket.window);
            !bucket.requests.is_empty()
        });
        limits.last_cleanup = now;
        cleaned = true;
    }

    let key = (bucket, ip);
    if !limits.buckets.contains_key(&key)
        && limits.buckets.len() >= MAX_RATE_LIMIT_BUCKETS
        && !cleaned
    {
        limits.buckets.retain(|_, bucket| {
            bucket
                .requests
                .retain(|request| now.duration_since(*request) < bucket.window);
            !bucket.requests.is_empty()
        });
        limits.last_cleanup = now;
    }
    if !limits.buckets.contains_key(&key) && limits.buckets.len() >= MAX_RATE_LIMIT_BUCKETS {
        return Err(RateLimitError::Unavailable);
    }
    let bucket = limits
        .buckets
        .entry(key)
        .or_insert_with(|| RateLimitBucket {
            requests: VecDeque::new(),
            window,
        });
    bucket
        .requests
        .retain(|request| now.duration_since(*request) < bucket.window);
    if bucket.requests.len() >= max_requests {
        return Err(RateLimitError::Exceeded);
    }
    bucket.requests.push_back(now);
    Ok(())
}

#[server]
pub async fn search_properties(filter: ListingFilter) -> Result<Page<Listing>, ServerFnError> {
    let repo = use_context::<Arc<dyn ListingRepo>>()
        .ok_or_else(|| ServerFnError::new("Listing service is unavailable"))?;
    let mut filter = filter;
    filter.normalize();
    filter
        .validate()
        .map_err(|error| ServerFnError::new(format!("{error:?}")))?;
    repo.search(&filter)
        .await
        .map_err(|error| ServerFnError::new(format!("{error:?}")))
}

#[server]
pub async fn property_by_id(id: i64) -> Result<Option<Listing>, ServerFnError> {
    let repo = use_context::<Arc<dyn ListingRepo>>()
        .ok_or_else(|| ServerFnError::new("Listing service is unavailable"))?;
    repo.find_by_id(id)
        .await
        .map_err(|error| ServerFnError::new(format!("{error:?}")))
}

#[server]
pub async fn property_by_reference(reference: String) -> Result<Option<Listing>, ServerFnError> {
    let repo = use_context::<Arc<dyn ListingRepo>>()
        .ok_or_else(|| ServerFnError::new("Listing service is unavailable"))?;
    let reference = reference.trim();
    if reference.is_empty() || reference.len() > 180 || reference.chars().any(char::is_control) {
        return Err(ServerFnError::new("Invalid property reference"));
    }

    if let Ok(id) = reference.parse::<i64>() {
        if id <= 0 {
            return Err(ServerFnError::new("Invalid property reference"));
        }
        return repo
            .find_by_id(id)
            .await
            .map_err(|error| ServerFnError::new(format!("{error:?}")));
    }

    repo.find_by_slug(reference)
        .await
        .map_err(|error| ServerFnError::new(format!("{error:?}")))
}

#[server]
pub async fn recently_sold_properties() -> Result<Vec<Listing>, ServerFnError> {
    let repo = use_context::<Arc<dyn ListingRepo>>()
        .ok_or_else(|| ServerFnError::new("Listing service is unavailable"))?;
    repo.recently_sold()
        .await
        .map_err(|error| ServerFnError::new(format!("{error:?}")))
}

#[server]
pub async fn property_images(id: i64) -> Result<Vec<ListingImage>, ServerFnError> {
    if id <= 0 {
        return Err(ServerFnError::new("Invalid property reference"));
    }
    let repo = use_context::<Arc<dyn ListingRepo>>()
        .ok_or_else(|| ServerFnError::new("Listing service is unavailable"))?;
    repo.images_by_listing_id(id)
        .await
        .map_err(|error| ServerFnError::new(format!("{error:?}")))
}

#[server]
pub async fn property_categories() -> Result<Vec<CategoryCount>, ServerFnError> {
    let repo = use_context::<Arc<dyn ListingRepo>>()
        .ok_or_else(|| ServerFnError::new("Listing service is unavailable"))?;
    repo.category_counts()
        .await
        .map_err(|error| ServerFnError::new(format!("{error:?}")))
}

#[server]
pub async fn property_cities() -> Result<Vec<CityCount>, ServerFnError> {
    let repo = use_context::<Arc<dyn ListingRepo>>()
        .ok_or_else(|| ServerFnError::new("Listing service is unavailable"))?;
    repo.city_counts()
        .await
        .map_err(|error| ServerFnError::new(format!("{error:?}")))
}

#[server]
pub async fn public_testimonials() -> Result<Vec<Testimonial>, ServerFnError> {
    let repo = use_context::<Arc<dyn shared::ports::TestimonialRepo>>()
        .ok_or_else(|| ServerFnError::new("Testimonial service is unavailable"))?;
    repo.list_public()
        .await
        .map_err(|error| ServerFnError::new(format!("{error:?}")))
}

#[allow(clippy::too_many_arguments)]
#[server]
pub async fn send_contact(
    name: String,
    email: String,
    phone: String,
    message: String,
    intent: String,
    website: String,
    listing_id: Option<i64>,
    tour_type: String,
    tour_date: String,
    tour_time: String,
    consent: String,
    property_address: String,
    send_guides: Option<String>,
) -> Result<(), ServerFnError> {
    let name = name.trim().to_owned();
    let mut email = email.trim().to_owned();
    let mut phone = phone.trim().to_owned();
    let mut message = message.trim().to_owned();
    let intent = intent.trim().to_owned();
    let website = website.trim().to_owned();
    let property_address = property_address.trim();
    let send_guides = send_guides.map(|value| value.trim().to_owned());
    let consent = consent.trim().to_owned();

    let connect_info = leptos_axum::extract::<axum::extract::ConnectInfo<std::net::SocketAddr>>()
        .await
        .map_err(|_| ServerFnError::new("Could not verify the request source"))?;
    let headers = leptos_axum::extract::<axum::http::HeaderMap>()
        .await
        .map_err(|_| ServerFnError::new("Could not verify the request source"))?;
    let trust_proxy_headers =
        use_context::<shared::network::TrustProxyHeaders>().is_some_and(|setting| setting.0);
    let ip = if trust_proxy_headers {
        headers
            .get("x-real-ip")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.parse().ok())
            .unwrap_or(connect_info.0.ip())
    } else {
        connect_info.0.ip()
    };
    check_rate_limit("lead", ip, 5, Duration::from_secs(600)).map_err(|error| {
        ServerFnError::new(match error {
            RateLimitError::Exceeded => "Too many messages. Please try again later.",
            RateLimitError::Unavailable => "The contact service is temporarily unavailable.",
        })
    })?;

    let repo = use_context::<Arc<dyn LeadRepo>>()
        .ok_or_else(|| ServerFnError::new("Contact service is unavailable"))?;
    if consent.trim() != "true" {
        return Err(ServerFnError::new(
            "Please provide consent before sending your inquiry.",
        ));
    }
    if send_guides.as_deref().is_some_and(|value| value != "true") {
        return Err(ServerFnError::new("Invalid guide request."));
    }
    if let Some(id) = listing_id {
        if id <= 0 {
            return Err(ServerFnError::new("Invalid property reference."));
        }
    }

    let tour_type = tour_type.trim();
    let tour_date = tour_date.trim();
    let tour_time = tour_time.trim();
    if !tour_type.is_empty() && !matches!(tour_type, "in_person" | "video_chat") {
        return Err(ServerFnError::new("Invalid tour format."));
    }
    if !tour_date.is_empty()
        && (tour_date.len() != 10
            || !tour_date.chars().enumerate().all(|(index, character)| {
                matches!(index, 4 | 7) == (character == '-')
                    || (!matches!(index, 4 | 7) && character.is_ascii_digit())
            }))
    {
        return Err(ServerFnError::new("Enter a valid preferred tour date."));
    }
    if !tour_time.is_empty() {
        let time_bytes = tour_time.as_bytes();
        if time_bytes.len() != 5
            || time_bytes[2] != b':'
            || !time_bytes[..2].iter().all(u8::is_ascii_digit)
            || !time_bytes[3..].iter().all(u8::is_ascii_digit)
            || tour_time[..2].parse::<u8>().is_err()
            || tour_time[3..].parse::<u8>().is_err()
            || tour_time[..2].parse::<u8>().unwrap_or(24) > 23
            || tour_time[3..].parse::<u8>().unwrap_or(60) > 59
        {
            return Err(ServerFnError::new("Enter a valid preferred tour time."));
        }
    }
    if !email.is_empty() && !email.contains('@') && phone.trim().is_empty() {
        phone = email;
        email = String::new();
    }

    if property_address.chars().any(char::is_control) {
        return Err(ServerFnError::new(
            "Property address must not contain control characters.",
        ));
    }
    if !property_address.is_empty() {
        message.push_str(&format!("\n\nProperty address: {property_address}"));
    }
    if send_guides.as_deref() == Some("true") {
        message.push_str("\n\nFree buyer and seller guides requested.");
    }
    if !tour_type.is_empty() || !tour_date.is_empty() || !tour_time.is_empty() {
        let format = match tour_type {
            "in_person" => "In-person",
            "video_chat" => "Video chat",
            _ => "Unspecified",
        };
        message.push_str(&format!("\n\nTour preference: {format}"));
        if !tour_date.is_empty() {
            message.push_str(&format!(" on {tour_date}"));
        }
        if !tour_time.is_empty() {
            message.push_str(&format!(" at {tour_time}"));
        }
    }

    let lead = NewLead {
        name,
        email,
        phone,
        message,
        intent: Some(intent),
        website,
        listing_id,
        consent_given: true,
        consent_text: crate::brand::TCPA_NOTICE.to_owned(),
    };
    if lead.is_spam() {
        return Ok(());
    }

    let lead = lead
        .validated()
        .map_err(|error| ServerFnError::new(format!("{error:?}")))?;
    repo.insert(lead)
        .await
        .map_err(|error| ServerFnError::new(format!("{error:?}")))
}
