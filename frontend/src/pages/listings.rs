use leptos::prelude::*;
use leptos_meta::{Link as CanonicalLink, Meta, Title};
use leptos_router::hooks::use_query_map;

use crate::{
    brand,
    components::{listings_card::ListingCard, pagination::Pagination, search_box::SearchBox},
    server_fns::search_properties,
};
use shared::{format::format_price, listing::ListingFilter, Category};

fn encode_query_component(value: &str) -> String {
    let mut encoded = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            encoded.push(char::from(byte));
        } else {
            use std::fmt::Write;
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    encoded
}

#[component]
pub fn ListingsPage() -> impl IntoView {
    let query = use_query_map();
    let filter = move || {
        let query = query.read();
        ListingFilter {
            q: query.get("q"),
            city: query.get("city"),
            category: query.get("category").as_deref().and_then(Category::parse),
            status: Some("all".to_owned()),
            sort: None,
            min_price: query.get("min_price").and_then(|value| value.parse().ok()),
            max_price: query.get("max_price").and_then(|value| value.parse().ok()),
            beds: query.get("beds").and_then(|value| value.parse().ok()),
            min_bath: query.get("min_bath").and_then(|value| value.parse().ok()),
            page: query
                .get("page")
                .and_then(|value| value.parse().ok())
                .unwrap_or(1),
            per_page: 48,
        }
    };
    let results = Resource::new(
        filter,
        |filter| async move { search_properties(filter).await },
    );

    let filter_for_links = move || {
        let filter = filter();
        let mut pairs = Vec::new();
        if let Some(q) = filter.q {
            pairs.push(format!("q={}", encode_query_component(&q)));
        }
        if let Some(city) = filter.city {
            pairs.push(format!("city={}", encode_query_component(&city)));
        }
        if let Some(category) = filter.category {
            pairs.push(format!("category={}", category.as_str()));
        }
        if let Some(status) = filter.status {
            if status != "all" {
                pairs.push(format!("status={status}"));
            }
        }
        if let Some(min_price) = filter.min_price {
            pairs.push(format!("min_price={min_price}"));
        }
        if let Some(max_price) = filter.max_price {
            pairs.push(format!("max_price={max_price}"));
        }
        if let Some(beds) = filter.beds {
            pairs.push(format!("beds={beds}"));
        }
        if let Some(min_bath) = filter.min_bath {
            pairs.push(format!("min_bath={min_bath}"));
        }
        let query = pairs.join("&");
        if query.is_empty() {
            "/properties?".to_owned()
        } else {
            format!("/properties?{query}")
        }
    };

    view! {
        <Title text=format!("Explore California Properties | {}", brand::NAME)/>
        <Meta name="description" content=format!("Browse available California homes, condos, apartments and land with {}.", brand::NAME)/>
        <Meta property="og:type" content="website"/>
        <Meta property="og:site_name" content=brand::NAME/>
        <Meta property="og:title" content=format!("Explore California Properties | {}", brand::NAME)/>
        <Meta property="og:description" content=format!("Browse available California homes, condos, apartments and land with {}.", brand::NAME)/>
        {brand::canonical_url("/properties").map(|url| view! { <Meta property="og:url" content=url/> })}
        {brand::canonical_url("/brand/california-home-showcase.jpg").map(|url| view! {
            <Meta property="og:image" content=url/>
        })}
        <Meta name="twitter:card" content="summary_large_image"/>
        <Meta name="twitter:title" content=format!("Explore California Properties | {}", brand::NAME)/>
        <Meta name="twitter:description" content=format!("Browse available California homes, condos, apartments and land with {}.", brand::NAME)/>
        {brand::canonical_url("/properties").map(|url| view! { <CanonicalLink rel="canonical" href=url/> })}
        <Meta name="robots" content=move || {
            if query.read().get("saved").as_deref() == Some("1") {
                "noindex, follow"
            } else {
                "index, follow"
            }
        }/>
        <div class="listings-page">
            <section class="page-hero">
                <div class="container">
                    <span>{format!("{} {}", brand::WORDMARK, brand::TAGLINE)}</span>
                    <h1>"Explore Properties"</h1>
                    <p>"Discover homes and real estate opportunities across California."</p>
                </div>
            </section>

            <section class="listings-content">
                <div class="container">
                    <SearchBox/>
                    <div id="saved-properties-results" class="listing-grid" hidden></div>

                    <Suspense fallback=|| view! { <p class="data-loading">"Loading available properties…"</p> }>
                        {move || match results.get() {
                            Some(Ok(page)) if page.items.is_empty() => view! {
                                <div class="listings-empty-state">
                                    <h2>"No Properties Found"</h2>
                                    <p>"Try a different city or price range, or ask the agent to help with a personal search."</p>
                                    <a class="hero-button" href="/properties">"Show All Properties"</a>
                                </div>
                            }.into_any(),
                            Some(Ok(page)) => {
                                let total = page.total;
                                let current_page = page.page;
                                let total_pages = page.total_pages();
                                let pages_base = filter_for_links();
                                let page_separator = if pages_base.ends_with('?') {
                                    ""
                                } else {
                                    "&"
                                };
                                let return_to = format!(
                                    "{pages_base}{page_separator}page={current_page}"
                                );
                                view! {
                                    <p class="results-count">{format!("{} properties found", total)}</p>
                                    <section class="discovery-filters" aria-label="Instant property filters">
                                        <label>"City or keyword"
                                            <input id="discovery-query" type="search" placeholder="City, address, or keyword"/>
                                        </label>
                                        <label>"Minimum price"
                                            <input id="discovery-min-price" type="number" min="0" step="25000" placeholder="$ Min"/>
                                        </label>
                                        <label>"Maximum price"
                                            <input id="discovery-max-price" type="number" min="0" step="25000" placeholder="$ Max"/>
                                        </label>
                                        <label>"Beds"
                                            <select id="discovery-beds">
                                                <option value="">"Any"</option>
                                                <option value="1">"1+"</option>
                                                <option value="2">"2+"</option>
                                                <option value="3">"3+"</option>
                                                <option value="4">"4+"</option>
                                                <option value="5">"5+"</option>
                                            </select>
                                        </label>
                                        <label>"Baths"
                                            <select id="discovery-baths">
                                                <option value="">"Any"</option>
                                                <option value="1">"1+"</option>
                                                <option value="2">"2+"</option>
                                                <option value="3">"3+"</option>
                                                <option value="4">"4+"</option>
                                            </select>
                                        </label>
                                        <label>"Property type"
                                            <select id="discovery-type">
                                                <option value="">"All types"</option>
                                                <option value="single-family">"Single Family"</option>
                                                <option value="multi family">"Apartments"</option>
                                                <option value="condos">"Condos"</option>
                                                <option value="land">"Land"</option>
                                            </select>
                                        </label>
                                        <label>"Listing status"
                                            <select id="discovery-status">
                                                <option value="all">"All"</option>
                                                <option value="active">"Active"</option>
                                                <option value="pending">"Pending"</option>
                                                <option value="sold">"Sold"</option>
                                            </select>
                                        </label>
                                    </section>
                                    <div class="property-results-toolbar">
                                        <div class="property-view-switch mobile-property-view-switch" role="group" aria-label="Property display">
                                            <button type="button" class="property-view-button is-active" data-property-view="list" aria-pressed="true">"List"</button>
                                            <button type="button" class="property-view-button" data-property-view="map" aria-pressed="false">"Map"</button>
                                        </div>
                                        <div class="property-view-switch" role="group" aria-label="Property display">
                                            <button type="button" class="property-view-button is-active" data-property-view="list" aria-pressed="true">"List"</button>
                                            <button type="button" class="property-view-button" data-property-view="map" aria-pressed="false">"Map"</button>
                                        </div>
                                        <p class="map-location-note">"Select a property or price pin to explore. Map locations are approximate."</p>
                                    </div>
                                    <div class="property-results-layout">
                                    <div id="property-list-view" class="listing-grid property-listing-scroll" data-property-list>
                                        {page.items.into_iter().enumerate().map(|(index, listing)| {
                                            let featured = total >= 3 && index == 0;
                                            let href = listing.source_url.clone().unwrap_or_else(|| {
                                                format!(
                                                    "/listing/{}?return_to={}",
                                                    listing.slug,
                                                    encode_query_component(&return_to)
                                                )
                                            });
                                            let display_price = if listing.price > 0 { format_price(listing.price) } else { "Contact for price".to_owned() };
                                            view! {
                                                <ListingCard
                                                    property_id=listing.id
                                                    title=listing.title
                                                    city=format!("{}, {}", listing.city, listing.state)
                                                    address=listing.address
                                                    category=listing.category.as_str().to_owned()
                                                    price=display_price
                                                    href=href
                                                    image_url=listing.cover_image_url
                                                    sample=listing.is_demo
                                                    bedrooms=Some(listing.bedrooms)
                                                    bathrooms=Some(listing.bathrooms.round() as i32)
                                                    area_sqft=Some(i64::from(listing.sqft))
                                                    price_value=listing.price
                                                    bath_count=listing.bathrooms
                                                    latitude=listing.latitude.unwrap_or_default()
                                                    longitude=listing.longitude.unwrap_or_default()
                                                    listing_status=listing.status.as_str().to_owned()
                                                    featured=featured
                                                />
                                            }
                                        }).collect_view()}
                                    </div>
                                    <section id="property-map-view" class="property-map-panel" aria-label="Map of matching properties" hidden>
                                        <div class="property-map-heading">
                                            <p>"Approximate locations · Greater Sacramento and Northern California"</p>
                                            <button type="button" class="btn btn-secondary" data-map-fit>"Show Surrounding Properties"</button>
                                        </div>
                                        <div id="property-map" class="property-map" role="application" aria-label="Interactive map showing approximate property locations"></div>
                                    </section>
                                    </div>
                                    <p id="saved-properties-empty" class="listings-empty-state" hidden>
                                        "You have not saved any properties on this page yet."
                                    </p>
                                    <Pagination current_page= current_page total_pages=total_pages base_url=pages_base/>
                                }.into_any()
                            }
                            Some(Err(_)) => view! {
                                <div class="listings-empty-state">
                                    <h2>"Properties are unavailable"</h2>
                                    <p>"Please try again in a moment, or contact the agent for current listings."</p>
                                </div>
                            }.into_any(),
                            None => ().into_any(),
                        }}
                    </Suspense>
                </div>
            </section>
        </div>
    }
}
