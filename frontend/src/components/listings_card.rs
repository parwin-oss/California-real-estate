use leptos::prelude::*;

#[component]
pub fn ListingCard(
    property_id: i64,
    title: String,
    city: String,
    category: String,
    price: String,
    href: String,
    image_url: Option<String>,
    bedrooms: Option<i32>,
    bathrooms: Option<i32>,
    area_sqft: Option<i64>,
    #[prop(optional)] address: Option<String>,
    #[prop(optional)] sample: bool,
    #[prop(optional)] featured: bool,
    #[prop(optional)] price_value: Option<i64>,
    #[prop(optional)] bath_count: Option<f32>,
    #[prop(optional)] listing_status: Option<String>,
    #[prop(optional)] latitude: Option<f64>,
    #[prop(optional)] longitude: Option<f64>,
) -> impl IntoView {
    let title_for_img = title.clone();
    let category_label = if matches!(
        category.trim().to_ascii_lowercase().as_str(),
        "house" | "houses" | "single-family" | "single family"
    ) {
        "Single Family".to_owned()
    } else {
        category.replace('-', " ")
    };
    let map_city = city.clone();
    let map_price = price.clone();
    let has_property_photo = image_url.as_ref().is_some_and(|url| !url.trim().is_empty());
    let map_category = category_label.clone();
    let display_status = listing_status
        .clone()
        .unwrap_or_else(|| "active".to_owned());

    view! {
    <article
        class={if featured { "listing-card listing-card-featured" } else { "listing-card" }}
        data-property-id=property_id
        data-map-city=map_city
        data-map-price=map_price
        data-map-price-value=price_value.unwrap_or_default()
        data-map-beds=bedrooms.unwrap_or_default()
        data-map-baths=bath_count.unwrap_or_else(|| bathrooms.unwrap_or_default() as f32)
        data-map-category=map_category
        data-map-status=listing_status.unwrap_or_else(|| "active".to_owned())
        data-map-latitude=latitude.unwrap_or_default()
        data-map-longitude=longitude.unwrap_or_default()
    >
    <a class="listing-card-image" href=href.clone() aria-label=format!("View {title_for_img}")>
    {match image_url.filter(|url| !url.trim().is_empty()) {
    Some(url) => view! {
    <img
    src=url
    alt=title_for_img.clone()
    width="1200"
    height="900"
    loading="lazy"
    decoding="async"
    />
    }.into_any(),
    None => view! {
    <img
    src="/brand/california-home-showcase.jpg"
    alt="Representative California home photo; contact Najaf for property-specific images"
    width="1400"
    height="1000"
    loading="lazy"
    decoding="async"
    />
    }.into_any(),
    }}
    <span class="listing-image-label">{
        if sample {
            "Illustrative sample photo".to_owned()
        } else if has_property_photo {
            category_label
        } else {
            "Representative photo".to_owned()
        }
    }</span>
    <span class="listing-photo-price">{price.clone()}</span>
    {(display_status != "active").then(|| view! {
        <span class=format!("listing-status-badge status-{}", display_status)>
            {display_status.replace('_', " ")}
        </span>
    })}
    {sample.then(|| view! {
        <span class="listing-demo-badge">"Illustrative sample · not for sale"</span>
    })}
    </a>
    <button
        class="favorite-toggle"
        type="button"
        data-favorite-id=property_id
        aria-label="Save property"
        aria-pressed="false"
    >"♡"</button>

    <div class="listing-card-content">
    <div class="listing-card-heading">
    <h3>
    // ۳. حالا title اصلی با خیال راحت اینجا استفاده می‌شود
    <a href=href.clone()>{title}</a>
    </h3>
    <p class="listing-card-city">{city.to_uppercase()}</p>
    {address.filter(|value| !value.trim().is_empty()).map(|value| view! {
        <p class="listing-card-address">{value}</p>
    })}
    {sample.then(|| view! {
        <p class="listing-card-sample-note">"Illustrative sample only · not for sale"</p>
    })}
    </div>

    <p class="listing-card-price">{price}</p>

    <div class="listing-card-details">
    {move || {
    bedrooms.map(|value| {
    view! {
    <span>
    <strong>{value}</strong>
    " Beds"
    </span>
    }
    })
    }}

    {move || {
    bathrooms.map(|value| {
    view! {
    <span>
    <strong>{value}</strong>
    " Baths"
    </span>
    }
    })
    }}

    {move || {
    area_sqft.map(|value| {
    view! {
    <span>
    <strong>{value}</strong>
    " Sq Ft"
    </span>
    }
    })
    }}
    </div>

                    <a class="listing-card-link" href=href>
                        "View Details"
                        <span aria-hidden="true">"→"</span>
                    </a>
    </div>
    </article>
    }
}
