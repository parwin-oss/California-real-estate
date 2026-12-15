use leptos::prelude::*;
use leptos_meta::{Link as CanonicalLink, Meta, Title};
use leptos_router::hooks::{use_params_map, use_query_map};

use crate::{
    brand,
    components::contact_form::ContactForm,
    server_fns::{property_by_reference, property_images},
};
use shared::format::format_price;
use shared::listing_image::ListingImage;

#[cfg(feature = "ssr")]
fn set_response_status(status: axum::http::StatusCode) {
    if let Some(options) = use_context::<leptos_axum::ResponseOptions>() {
        options.set_status(status);
    }
}

fn encode_component(value: &str) -> String {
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

fn group_property_features(features: &str) -> (Vec<(String, Vec<String>)>, Vec<String>) {
    let headings = [
        ("exterior details", "Exterior Details"),
        ("utilities", "Utilities"),
        ("school details", "School Details"),
        ("community information", "Community Information"),
    ];
    let mut groups: Vec<(String, Vec<String>)> = Vec::new();
    let mut general = Vec::new();

    for entry in features
        .split(['\n', ';', '|'])
        .map(str::trim)
        .filter(|entry| !entry.is_empty())
    {
        let Some((label, value)) = entry.split_once(':') else {
            general.push(entry.to_owned());
            continue;
        };
        let value = value.trim();
        if value.is_empty()
            || matches!(
                value.to_ascii_lowercase().as_str(),
                "no" | "none" | "n/a" | "false"
            )
        {
            continue;
        }
        let label = label.trim();
        if matches!(
            label.to_ascii_lowercase().as_str(),
            "video tour" | "virtual tour" | "photo url" | "gallery photo"
        ) {
            continue;
        }
        if let Some((_, heading)) = headings
            .iter()
            .find(|(known, _)| label.eq_ignore_ascii_case(known))
        {
            if let Some((_, values)) = groups.iter_mut().find(|(current, _)| current == heading) {
                values.push(value.to_owned());
            } else {
                groups.push(((*heading).to_owned(), vec![value.to_owned()]));
            }
        } else {
            general.push(entry.to_owned());
        }
    }

    (groups, general)
}

fn property_tour_embeds(features: &str) -> Vec<(String, bool)> {
    features
        .split(['\n', ';', '|'])
        .filter_map(|entry| entry.trim().split_once(':'))
        .filter(|(label, _)| {
            matches!(
                label.trim().to_ascii_lowercase().as_str(),
                "video tour" | "virtual tour"
            )
        })
        .filter_map(|(_, value)| tour_embed(value.trim()))
        .collect()
}

fn tour_embed(url: &str) -> Option<(String, bool)> {
    if let Some(id) = url
        .strip_prefix("https://www.youtube.com/watch?v=")
        .or_else(|| url.strip_prefix("https://youtube.com/watch?v="))
    {
        let id = id.split('&').next()?;
        if valid_video_id(id) {
            return Some((
                format!("https://www.youtube-nocookie.com/embed/{id}"),
                false,
            ));
        }
    }

    if let Some(id) = url
        .strip_prefix("https://youtu.be/")
        .or_else(|| url.strip_prefix("https://www.youtu.be/"))
    {
        let id = id.split(['?', '&', '/']).next()?;
        if valid_video_id(id) {
            return Some((
                format!("https://www.youtube-nocookie.com/embed/{id}"),
                false,
            ));
        }
    }

    if let Some(id) = url
        .strip_prefix("https://vimeo.com/")
        .or_else(|| url.strip_prefix("https://www.vimeo.com/"))
    {
        let id = id.split(['?', '&', '/']).next()?;
        if !id.is_empty() && id.bytes().all(|byte| byte.is_ascii_digit()) {
            return Some((format!("https://player.vimeo.com/video/{id}"), false));
        }
    }

    let path = url.split('?').next().unwrap_or_default();
    if (path.starts_with("https://") || path.starts_with("/uploads/"))
        && path.to_ascii_lowercase().ends_with(".mp4")
        && !path.contains("..")
    {
        return Some((url.to_owned(), true));
    }
    None
}

fn property_photo_urls(features: &str) -> Vec<String> {
    features
        .split(['\n', ';', '|'])
        .filter_map(|entry| entry.trim().split_once(':'))
        .filter(|(label, _)| {
            matches!(
                label.trim().to_ascii_lowercase().as_str(),
                "photo url" | "gallery photo"
            )
        })
        .filter_map(|(_, value)| {
            let url = value.trim();
            (url.starts_with("https://") && !url.chars().any(char::is_control))
                .then(|| url.to_owned())
        })
        .collect()
}

fn merge_photo_urls(mut images: Vec<ListingImage>, photo_urls: &[String]) -> Vec<ListingImage> {
    for (index, url) in photo_urls.iter().enumerate() {
        if images.iter().any(|image| image.path == *url) {
            continue;
        }
        images.push(ListingImage {
            id: -(index as i64) - 1,
            path: url.clone(),
            thumbnail_path: url.clone(),
            room: "exterior".to_owned(),
            caption: String::new(),
            width: 0,
            height: 0,
            position: index as i32,
            is_cover: false,
        });
    }
    images
}

fn valid_video_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

fn currency_amount(value: f64) -> String {
    format_price(value.max(0.0).round() as i64)
}

#[component]
fn PropertyPaymentCard(price: i64) -> impl IntoView {
    let price = price.max(0) as f64;
    let down_payment = RwSignal::new((price * 0.20).round());
    let down_payment_percent = RwSignal::new(20.0_f64);
    let annual_rate = RwSignal::new(6.5_f64);
    let property_tax_rate = RwSignal::new(1.15_f64);
    let monthly_hoa = RwSignal::new(0.0_f64);
    let payment = move || {
        let down = down_payment.get().clamp(0.0, price);
        let loan = price - down;
        let monthly_rate = annual_rate.get() / 1200.0;
        let principal_interest = if loan == 0.0 {
            0.0
        } else if monthly_rate == 0.0 {
            loan / 360.0
        } else {
            loan * monthly_rate / (1.0 - (1.0 + monthly_rate).powf(-360.0))
        };
        let tax = price * property_tax_rate.get() / 100.0 / 12.0;
        let insurance = 150.0;
        let hoa = monthly_hoa.get().max(0.0);
        let pmi = if price > 0.0 && down / price < 0.20 {
            loan * 0.005 / 12.0
        } else {
            0.0
        };
        let total = principal_interest + tax + insurance + hoa + pmi;
        (total, principal_interest, tax, insurance, hoa, pmi)
    };

    view! {
        <section class="property-analysis-card property-payment-card" aria-labelledby="property-payment-title">
            <p class="property-analysis-eyebrow">"PLAN YOUR MONTHLY COST"</p>
            <h2 id="property-payment-title">"California ownership estimator"</h2>
            {if price > 0.0 {
                view! {
                    <>
                        <div class="property-payment-controls">
                            <label for="property-down-percent">"Down payment (%)"
                                <input
                                    id="property-down-percent"
                                    type="number"
                                    min="0"
                                    max="100"
                                    step="1"
                                    prop:value=move || format!("{:.1}", down_payment_percent.get())
                                    on:input=move |event| {
                                        if let Ok(value) = event_target_value(&event).parse::<f64>() {
                                            if value.is_finite() {
                                                let percent = value.clamp(0.0, 100.0);
                                                down_payment_percent.set(percent);
                                                down_payment.set((price * percent / 100.0).round());
                                            }
                                        }
                                    }
                                />
                            </label>
                            <label for="property-interest-rate">"Annual interest rate (%)"
                                <input
                                    id="property-interest-rate"
                                    type="number"
                                    min="0"
                                    max="30"
                                    step="0.05"
                                    prop:value=move || annual_rate.get().to_string()
                                    on:input=move |event| {
                                        if let Ok(value) = event_target_value(&event).parse::<f64>() {
                                            if value.is_finite() {
                                                annual_rate.set(value.clamp(0.0, 30.0));
                                            }
                                        }
                                    }
                                />
                            </label>
                            <label for="property-tax-rate">"Estimated annual property tax (%)"
                                <input
                                    id="property-tax-rate"
                                    type="number"
                                    min="0"
                                    max="10"
                                    step="0.05"
                                    prop:value=move || property_tax_rate.get().to_string()
                                    on:input=move |event| {
                                        if let Ok(value) = event_target_value(&event).parse::<f64>() {
                                            if value.is_finite() {
                                                property_tax_rate.set(value.clamp(0.0, 10.0));
                                            }
                                        }
                                    }
                                />
                            </label>
                            <label for="property-hoa">"Monthly HOA (if applicable)"
                                <input
                                    id="property-hoa"
                                    type="number"
                                    min="0"
                                    step="25"
                                    value="0"
                                    on:input=move |event| {
                                        if let Ok(value) = event_target_value(&event).parse::<f64>() {
                                            if value.is_finite() {
                                                monthly_hoa.set(value.max(0.0));
                                            }
                                        }
                                    }
                                />
                            </label>
                        </div>
                        {move || {
                            let (total, principal, tax, insurance, hoa, pmi) = payment();
                            let components = [
                                ("Principal & interest", principal, "payment-segment-principal"),
                                ("Property tax", tax, "payment-segment-tax"),
                                ("Insurance estimate", insurance, "payment-segment-insurance"),
                                ("HOA", hoa, "payment-segment-hoa"),
                                ("Estimated PMI", pmi, "payment-segment-pmi"),
                            ];
                            view! {
                                <>
                                    <div class="property-payment-total">
                                        <span>"Estimated total per month"</span>
                                        <strong>{currency_amount(total)}</strong>
                                    </div>
                                    <div class="payment-stack" role="img" aria-label="Visual breakdown of estimated monthly housing costs">
                                        {components.iter().map(|(_, amount, class_name)| {
                                            let width = if total > 0.0 { amount / total * 100.0 } else { 0.0 };
                                            view! {
                                                <span
                                                    class=(*class_name).to_owned()
                                                    style=format!("width: {width:.2}%")
                                                    aria-hidden="true"
                                                ></span>
                                            }
                                        }).collect_view()}
                                    </div>
                                    <dl class="property-payment-breakdown">
                                        {components.into_iter().map(|(label, amount, class_name)| view! {
                                            <div>
                                                <dt><span class=format!("payment-key {class_name}")></span>{label}</dt>
                                                <dd>{currency_amount(amount)}</dd>
                                            </div>
                                        }).collect_view()}
                                    </dl>
                                    <p class="property-loan-summary">
                                        {format!("{:.0}% down · {} loan amount", down_payment.get() / price * 100.0, currency_amount(price - down_payment.get()))}
                                    </p>
                                </>
                            }
                        }}
                        <p class="property-analysis-disclaimer">
                            "Illustration assumes a 30-year fixed loan and $150/month insurance. Property tax and HOA are editable estimates; PMI is estimated below 20% down. Actual rates, assessments, insurance, HOA, and loan terms vary. Not a loan offer."
                        </p>
                    </>
                }.into_any()
            } else {
                view! {
                    <p class="property-analysis-disclaimer">"A payment estimate is unavailable because this listing does not have a published price."</p>
                }.into_any()
            }}
        </section>
    }
}

#[component]
fn PropertyInsightsCard(price: i64) -> impl IntoView {
    let offer_strength = RwSignal::new("competitive".to_owned());
    let price = price.max(0) as f64;
    let low = (price * 0.96).round();
    let high = (price * 1.04).round();
    let rent_low = (price * 0.0055).round();
    let rent_high = (price * 0.0075).round();

    view! {
        <section class="property-analysis-card property-insights-card" aria-labelledby="property-insights-title">
            <p class="property-analysis-eyebrow">"MARKET VALUE & OFFER PLANNING"</p>
            <h2 id="property-insights-title">"Estimated value range"</h2>
            {if price > 0.0 {
                view! {
                    <div class="property-value-range">
                        <strong>{currency_amount(low)}</strong>
                        <span>"to"</span>
                        <strong>{currency_amount(high)}</strong>
                    </div>
                    <p class="property-analysis-caption">"Illustrative range of 4% below to 4% above the current asking price—not an appraisal or comparative market analysis."</p>
                    <div class="property-rent-estimate">
                        <span>"Illustrative monthly rent"</span>
                        <strong>{format!("{}–{}", currency_amount(rent_low), currency_amount(rent_high))}</strong>
                    </div>
                    <p class="property-analysis-caption">"A broad planning estimate based on 0.55%–0.75% of asking price per month. Local rent comparables, condition, and property rules can materially change this figure."</p>
                }.into_any()
            } else {
                view! { <p class="property-analysis-caption">"A value range is unavailable without a published asking price."</p> }.into_any()
            }}
            <label class="offer-strength-label" for="offer-strength">"Offer strength"
                <select
                    id="offer-strength"
                    prop:value=move || offer_strength.get()
                    on:change=move |event| offer_strength.set(event_target_value(&event))
                >
                    <option value="strong">"Strong"</option>
                    <option value="competitive">"Competitive"</option>
                    <option value="moderate">"Moderate"</option>
                </select>
            </label>
            <p class="offer-strength-guidance" aria-live="polite">
                {move || match offer_strength.get().as_str() {
                    "strong" => "A strong offer can pair a well-supported price with clear, prepared terms. It does not guarantee acceptance.",
                    "moderate" => "A moderate approach can preserve flexibility; compare terms with your budget and current property-specific information.",
                    _ => "A competitive offer balances price, timing, and terms with your priorities. Conditions and seller preferences vary.",
                }}
            </p>
        </section>
    }
}

fn district_highlight(city: &str) -> (&'static str, &'static str) {
    match city.trim().to_ascii_lowercase().as_str() {
        "roseville" => (
            "Roseville City School District (typically K–8) and Roseville Joint Union High School District (typically 9–12)",
            "District boundaries and school assignments vary by address.",
        ),
        "elk grove" => (
            "Elk Grove Unified School District (K–12)",
            "Verify the assigned schools for this property address.",
        ),
        "folsom" | "rancho cordova" => (
            "Folsom Cordova Unified School District (K–12 in served areas)",
            "District boundaries and school assignments vary by address.",
        ),
        "rocklin" => (
            "Rocklin Unified School District (K–12)",
            "Verify the assigned schools for this property address.",
        ),
        "lincoln" => (
            "Western Placer Unified School District (K–12 in served areas)",
            "District boundaries and school assignments vary by address.",
        ),
        "antelope" => (
            "Center Joint Unified School District (K–8 in served areas); high-school districts vary",
            "Check the specific address with the relevant districts.",
        ),
        "sacramento" => (
            "Sacramento City Unified School District (K–12 in served areas)",
            "Greater Sacramento includes multiple districts; verify by property address.",
        ),
        _ => (
            "School district and grade levels depend on the property address.",
            "Check current district attendance boundaries before relying on an assignment.",
        ),
    }
}

#[component]
fn PropertyNeighborhoodSection(city: String, postal_code: String) -> impl IntoView {
    let (district, district_note) = district_highlight(&city);
    view! {
        <section class="property-analysis-card property-neighborhood" aria-labelledby="property-neighborhood-title">
            <p class="property-analysis-eyebrow">"THE AREA AROUND THIS HOME"</p>
            <h2 id="property-neighborhood-title">"Neighborhood & getting around"</h2>
            <p class="neighborhood-overview">
                {format!("A snapshot for {}, CA {}. Nearby services, commute options, and neighborhood character vary by exact location.", city, postal_code)}
            </p>
            <div class="mobility-indicators">
                <div>
                    <span class="mobility-label">"Walkability"</span>
                    <strong>"Address-specific"</strong>
                    <p>"Sidewalks, destinations, and walking routes vary by block."</p>
                </div>
                <div>
                    <span class="mobility-label">"Bikeability"</span>
                    <strong>"Address-specific"</strong>
                    <p>"Bike routes and infrastructure vary across the area."</p>
                </div>
            </div>
            <div class="school-highlight">
                <h3>"Nearby public school districts"</h3>
                <p>{district}</p>
                <p class="property-analysis-caption">{district_note}</p>
                <div class="school-rating-note">
                    <span>"School ratings"</span>
                    <strong>"Not verified"</strong>
                </div>
                <p class="property-analysis-caption">"Confirm school assignments and current state report-card data directly with the district and California Department of Education."</p>
            </div>
            <div class="environment-note">
                <h3>"Flood & environmental note"</h3>
                <p>"This page does not verify a flood zone or environmental condition for the parcel. FEMA minimal-risk designations do not mean zero risk; check the current FEMA Flood Map Service Center and property disclosures."</p>
                <a href="https://msc.fema.gov/portal/home" target="_blank" rel="noopener noreferrer">"Check FEMA flood maps"</a>
            </div>
        </section>
    }
}

#[derive(Clone)]
enum GalleryMedia {
    Photo(ListingImage),
    Video { url: String, is_video: bool },
}

#[component]
fn PropertyGallery(
    images: Vec<ListingImage>,
    title: String,
    #[prop(optional)] tours: Vec<(String, bool)>,
    #[prop(default = 0)] initial_index: usize,
) -> impl IntoView {
    let media = images
        .into_iter()
        .map(GalleryMedia::Photo)
        .chain(
            tours
                .into_iter()
                .map(|(url, is_video)| GalleryMedia::Video { url, is_video }),
        )
        .collect::<Vec<_>>();
    let count = media.len();
    let main_media = media.clone();
    let thumbnail_media = media.clone();
    let lightbox_media = media.clone();
    let gallery_title = title.clone();
    let (active, set_active) = signal(initial_index.min(count.saturating_sub(1)));
    let (lightbox_open, set_lightbox_open) = signal(false);

    view! {
        <div class="property-gallery-content">
            <div class="property-gallery-main">
                {move || {
                    let selected = active.get().min(main_media.len().saturating_sub(1));
                    match main_media.get(selected) {
                        Some(GalleryMedia::Photo(image)) => view! {
                            <button
                                class="gallery-image-button"
                                type="button"
                                aria-label="Open property photo in full screen"
                                on:click=move |_| set_lightbox_open.set(true)
                            >
                                <img
                                    src=image.path.clone()
                                    alt=if image.caption.is_empty() { gallery_title.clone() } else { image.caption.clone() }
                                    width=image.width
                                    height=image.height
                                    fetchpriority=if selected == 0 { "high" } else { "auto"}
                                    decoding="async"
                                />
                            </button>
                        }.into_any(),
                        Some(GalleryMedia::Video { .. }) => view! {
                            <button
                                class="gallery-video-button"
                                type="button"
                                aria-label="Open property video in full screen"
                                on:click=move |_| set_lightbox_open.set(true)
                            >
                                <span class="gallery-video-play" aria-hidden="true">"▶"</span>
                                <span>"Play property tour"</span>
                            </button>
                        }.into_any(),
                        None => ().into_any(),
                    }
                }}
                {if count > 1 {
                    view! {
                        <button
                            class="gallery-control gallery-previous"
                            type="button"
                            aria-label="Previous property media"
                            on:click=move |_| set_active.update(|index| *index = if *index == 0 { count - 1 } else { *index - 1 })
                        >"‹"</button>
                        <button
                            class="gallery-control gallery-next"
                            type="button"
                            aria-label="Next property media"
                            on:click=move |_| set_active.update(|index| *index = (*index + 1) % count)
                        >"›"</button>
                        <span class="gallery-counter" aria-live="polite">
                            {move || format!("{} / {}", active.get() + 1, count)}
                        </span>
                    }.into_any()
                } else {
                    ().into_any()
                }}
            </div>
            {if count > 1 {
                view! {
                    <div class="property-gallery-thumbnails" aria-label="Property photos and videos">
                        {thumbnail_media.iter().enumerate().map(|(index, item)| {
                            let selected_index = index;
                            match item {
                                GalleryMedia::Photo(image) => {
                                    let thumbnail = image.thumbnail_path.clone();
                                    let alt = if image.caption.is_empty() {
                                        format!("Property photo {}", index + 1)
                                    } else {
                                        image.caption.clone()
                                    };
                                    view! {
                                        <button
                                            type="button"
                                            class="property-gallery-thumbnail"
                                            aria-label=format!("Show photo {}", index + 1)
                                            aria-pressed=move || active.get() == selected_index
                                            on:click=move |_| set_active.set(selected_index)
                                        >
                                            <img src=thumbnail alt=alt loading="lazy" decoding="async"/>
                                        </button>
                                    }.into_any()
                                }
                                GalleryMedia::Video { .. } => view! {
                                    <button
                                        type="button"
                                        class="property-gallery-thumbnail property-gallery-video-thumbnail"
                                        aria-label=format!("Play video tour {}", index + 1)
                                        aria-pressed=move || active.get() == selected_index
                                        on:click=move |_| set_active.set(selected_index)
                                    >
                                        <span aria-hidden="true">"▶"</span>
                                        <small>"VIDEO TOUR"</small>
                                    </button>
                                }.into_any(),
                            }
                        }).collect_view()}
                    </div>
                }.into_any()
            } else {
                ().into_any()
            }}
            {move || {
                let media = lightbox_media.clone();
                let title = title.clone();
                lightbox_open.get().then(move || {
                    let lightbox_media = media.clone();
                    let title = title.clone();
                    view! {
                        <div
                            class="property-lightbox"
                            role="dialog"
                            aria-modal="true"
                            aria-label="Property photo and video viewer"
                        >
                            <button class="lightbox-close" type="button" aria-label="Close media viewer" on:click=move |_| set_lightbox_open.set(false)>"×"</button>
                            {if count > 1 {
                                view! {
                                    <button class="lightbox-control lightbox-previous" type="button" data-lightbox-previous aria-label="Previous media" on:click=move |_| set_active.update(|index| *index = if *index == 0 { count - 1 } else { *index - 1 })>"‹"</button>
                                }.into_any()
                            } else { ().into_any() }}
                            <div class="lightbox-media" aria-live="polite">
                                {move || match lightbox_media.get(active.get()) {
                                    Some(GalleryMedia::Photo(image)) => view! {
                                        <img
                                            src=image.path.clone()
                                            alt=if image.caption.is_empty() { title.clone() } else { image.caption.clone() }
                                        />
                                    }.into_any(),
                                    Some(GalleryMedia::Video { url, is_video: true }) => view! {
                                        <video controls autoplay playsinline preload="metadata" aria-label="Property video tour">
                                            <source src=url type="video/mp4"/>
                                            "Your browser does not support embedded video."
                                        </video>
                                    }.into_any(),
                                    Some(GalleryMedia::Video { url, is_video: false }) => view! {
                                        <iframe
                                            src=url
                                            title="Property video or virtual tour"
                                            allow="autoplay; accelerometer; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share"
                                            allowfullscreen
                                            referrerpolicy="strict-origin-when-cross-origin"
                                        ></iframe>
                                    }.into_any(),
                                    None => ().into_any(),
                                }}
                            </div>
                            {if count > 1 {
                                view! {
                                    <button class="lightbox-control lightbox-next" type="button" data-lightbox-next aria-label="Next media" on:click=move |_| set_active.update(|index| *index = (*index + 1) % count)>"›"</button>
                                }.into_any()
                            } else { ().into_any() }}
                            <span class="lightbox-counter" aria-live="polite">
                                {move || format!("{} / {}", active.get() + 1, count)}
                            </span>
                        </div>
                    }
                })
            }}
        </div>
    }
}

#[component]
fn PropertyMediaViewer(
    images: Vec<ListingImage>,
    title: String,
    address: String,
    cover_image: Option<String>,
    tours: Vec<(String, bool)>,
) -> impl IntoView {
    let photo_images = images
        .iter()
        .filter(|image| !image.room.eq_ignore_ascii_case("floor_plan"))
        .cloned()
        .collect::<Vec<_>>();
    let floor_plan_images = images
        .into_iter()
        .filter(|image| image.room.eq_ignore_ascii_case("floor_plan"))
        .collect::<Vec<_>>();
    let (active_mode, set_active_mode) = signal("photos".to_owned());
    let map_url = format!(
        "https://www.google.com/maps?q={}&output=embed",
        encode_component(&address)
    );
    let has_tour = !tours.is_empty();
    let has_floor_plan = !floor_plan_images.is_empty();

    view! {
        <div class="property-media-viewer">
            <nav class="property-media-chips" aria-label="Property media">
                <button type="button" aria-pressed=move || active_mode.get() == "photos" on:click=move |_| set_active_mode.set("photos".to_owned())>"Photos"</button>
                <button
                    type="button"
                    disabled=!has_tour
                    aria-pressed=move || active_mode.get() == "video"
                    on:click=move |_| set_active_mode.set("video".to_owned())
                >"Video"</button>
                <button
                    type="button"
                    disabled=!has_floor_plan
                    aria-pressed=move || active_mode.get() == "floor-plan"
                    on:click=move |_| set_active_mode.set("floor-plan".to_owned())
                >"Floor plan"</button>
                <button type="button" aria-pressed=move || active_mode.get() == "map" on:click=move |_| set_active_mode.set("map".to_owned())>"Map"</button>
            </nav>
            <div class="property-media-content" aria-live="polite">
                {move || match active_mode.get().as_str() {
                    "video" => {
                        if tours.is_empty() {
                            ().into_any()
                        } else {
                            view! {
                                <PropertyGallery
                                    images=photo_images.clone()
                                    title=title.clone()
                                    tours=tours.clone()
                                    initial_index=photo_images.len()
                                />
                            }.into_any()
                        }
                    }
                    "floor-plan" => {
                        if floor_plan_images.is_empty() {
                            view! { <p class="property-media-unavailable">"No floor plan is available for this property."</p> }.into_any()
                        } else {
                            view! {
                                <div class="property-gallery-floor-plan">
                                    <PropertyGallery images=floor_plan_images.clone() title=title.clone()/>
                                </div>
                            }.into_any()
                        }
                    }
                    "map" => view! {
                        <iframe
                            class="property-location-map"
                            src=map_url.clone()
                            title=format!("Map for {address}")
                            referrerpolicy="no-referrer-when-downgrade"
                            allowfullscreen
                        ></iframe>
                    }.into_any(),
                    _ => {
                        if photo_images.is_empty() {
                            match cover_image.clone().filter(|url| !url.trim().is_empty()) {
                                Some(url) => view! {
                                    <PropertyGallery
                                        images=vec![ListingImage {
                                            id: 0,
                                            path: url.clone(),
                                            thumbnail_path: url,
                                            room: "exterior".to_owned(),
                                            caption: String::new(),
                                            width: 1600,
                                            height: 1000,
                                            position: 0,
                                            is_cover: true,
                                        }]
                                        title=title.clone()
                                        tours=tours.clone()
                                    />
                                }.into_any(),
                                None => view! {
                                    <div class="property-media-unavailable" role="img" aria-label="Property photos are not available">
                                        "Property photos are not available."
                                    </div>
                                }.into_any(),
                            }
                        } else {
                            view! {
                                <PropertyGallery
                                    images=photo_images.clone()
                                    title=title.clone()
                                    tours=tours.clone()
                                />
                            }.into_any()
                        }
                    }
                }}
            </div>
        </div>
    }
}

#[component]
pub fn ListingPage() -> impl IntoView {
    let params = use_params_map();
    let query = use_query_map();
    let listing = Resource::new(
        move || {
            let params = params.read();
            params.get("slug").or_else(|| params.get("id"))
        },
        |reference| async move {
            match reference {
                Some(reference) => property_by_reference(reference).await,
                None => Ok(None),
            }
        },
    );
    let listing_for_images = listing;
    let gallery_images = Resource::new(
        move || {
            let listing = listing_for_images.get()?;
            listing.ok()?.map(|property| property.id)
        },
        |id| async move {
            match id {
                Some(id) => property_images(id).await,
                None => Ok(Vec::new()),
            }
        },
    );

    view! {
        <Title text=format!("Property Details | {}", brand::NAME)/>
        <Meta name="description" content=format!("View property details and request a private showing with {}.", brand::NAME)/>
        <div class="listing-detail-page">
            <Suspense fallback=|| view! { <p class="data-loading">"Loading property details…"</p> }>
                {move || match listing.get() {
                    Some(Ok(Some(property))) => {
                        let title = property.title.clone();
                        let image = property.cover_image_url.clone();
                        let canonical_path = format!("/listing/{}", property.slug);
                        let canonical_url = brand::canonical_url(&canonical_path);
                        let category = property.category.label();
                        let id = property.id;
                        let price = if property.price > 0 {
                            format_price(property.price)
                        } else {
                            "Price on request".to_owned()
                        };
                        let description = property.description.split_whitespace().collect::<Vec<_>>().join(" ");
                        let meta_description = format!(
                            "{price} · {}, California. {}",
                            property.city,
                            description
                        )
                        .chars()
                        .take(200)
                        .collect::<String>();
                        let social_title = format!("{title} · {price} | {}", brand::NAME);
                        let social_image = image
                            .as_deref()
                            .and_then(|url| {
                                if url.starts_with("https://") {
                                    Some(url.to_owned())
                                } else {
                                    brand::canonical_url(url)
                                }
                            })
                            .or_else(|| brand::canonical_url("/brand/california-home-showcase.jpg"));
                        let structured_data = {
                            let mut address = serde_json::Map::new();
                            address.insert(
                                "@type".to_owned(),
                                serde_json::json!("PostalAddress"),
                            );
                            address.insert(
                                "streetAddress".to_owned(),
                                serde_json::json!(property.address),
                            );
                            address.insert(
                                "addressLocality".to_owned(),
                                serde_json::json!(property.city),
                            );
                            address.insert(
                                "addressRegion".to_owned(),
                                serde_json::json!(property.state),
                            );
                            address.insert(
                                "postalCode".to_owned(),
                                serde_json::json!(property.postal_code),
                            );
                            address.insert(
                                "addressCountry".to_owned(),
                                serde_json::json!("US"),
                            );
                            let mut residence = serde_json::Map::new();
                            residence.insert(
                                "@type".to_owned(),
                                serde_json::json!("Residence"),
                            );
                            residence.insert("name".to_owned(), serde_json::json!(title));
                            residence.insert(
                                "address".to_owned(),
                                serde_json::Value::Object(address),
                            );
                            if let Some(image) = &social_image {
                                residence.insert("image".to_owned(), serde_json::json!(image));
                            }
                            let mut listing = serde_json::Map::new();
                            listing.insert(
                                "@context".to_owned(),
                                serde_json::json!("https://schema.org"),
                            );
                            listing.insert(
                                "@type".to_owned(),
                                serde_json::json!("RealEstateListing"),
                            );
                            listing.insert("name".to_owned(), serde_json::json!(social_title));
                            listing.insert(
                                "description".to_owned(),
                                serde_json::json!(meta_description),
                            );
                            listing.insert(
                                "itemOffered".to_owned(),
                                serde_json::Value::Object(residence),
                            );
                            listing.insert(
                                "seller".to_owned(),
                                serde_json::json!({
                                    "@type": "RealEstateAgent",
                                    "name": brand::AGENT_NAME,
                                    "identifier": format!("CalDRE# {}", brand::AGENT_DRE),
                                    "worksFor": {
                                        "@type": "Organization",
                                        "name": brand::BROKERAGE_NAME
                                    }
                                }),
                            );
                            if let Some(url) = &canonical_url {
                                listing.insert("url".to_owned(), serde_json::json!(url));
                            }
                            if let Some(image) = &social_image {
                                listing.insert("image".to_owned(), serde_json::json!(image));
                            }
                            if property.price > 0 {
                                listing.insert(
                                    "offers".to_owned(),
                                    serde_json::json!({
                                        "@type": "Offer",
                                        "price": property.price,
                                        "priceCurrency": "USD"
                                    }),
                                );
                            }
                            brand::json_ld(serde_json::Value::Object(listing))
                        };
                        let email = format!(
                            "mailto:{}?subject={}",
                            brand::EMAIL,
                            encode_component(&format!("Showing request: {title}"))
                        );
                        let area = if property.category == shared::Category::Land {
                            format!("{:.2} acres", property.sqft as f64 / 43_560.0)
                        } else {
                            format!("{} sq ft", property.sqft)
                        };
                        let return_to = query
                            .read()
                            .get("return_to")
                            .filter(|url| *url == "/properties" || url.starts_with("/properties?"))
                            .unwrap_or_else(|| "/properties".to_owned());
                        let back_label = if return_to == "/properties" {
                            "← All properties"
                        } else {
                            "← Back to results"
                        };
                        let media_address = format!(
                            "{}, {}, CA {}",
                            property.address, property.city, property.postal_code
                        );
                        let photo_urls = property_photo_urls(&property.features);
                        let media_tours = property_tour_embeds(&property.features);
                        view! {
                            <Title text=format!("{title} | {}", brand::NAME)/>
                            <Meta name="description" content=meta_description.clone()/>
                            <Meta name="author" content=brand::AGENT_NAME/>
                            {canonical_url.clone().map(|url| view! { <CanonicalLink rel="canonical" href=url/> })}
                            <Meta property="og:title" content=social_title.clone()/>
                            <Meta property="og:type" content="website"/>
                            <Meta property="og:site_name" content=brand::NAME/>
                            <Meta property="og:description" content=meta_description.clone()/>
                            {canonical_url.map(|url| view! { <Meta property="og:url" content=url/> })}
                            {social_image.clone().map(|url| view! {
                                <Meta property="og:image" content=url/>
                            })}
                            <Meta name="twitter:card" content="summary_large_image"/>
                            <Meta name="twitter:title" content=social_title/>
                            <Meta name="twitter:description" content=meta_description/>
                            {social_image.map(|url| view! {
                                <Meta name="twitter:image" content=url/>
                            })}
                            <script type="application/ld+json" inner_html=structured_data></script>
                            <section class="detail-hero">
                                <div class="container">
                                    <a class="detail-back" href=return_to>{back_label}</a>
                                    <span class="detail-category">{category}</span>
                                    <h1>{title.clone()}</h1>
                                    <p>{format!("{}, {}, {}", property.city, property.state, property.postal_code)}</p>
                                    {property.is_demo.then(|| view! {
                                        <p class="demo-listing-disclosure">
                                            "Illustrative sample listing only · not a real property · not for sale. Photo and listing details are representative examples."
                                        </p>
                                    })}
                                </div>
                            </section>
                            <section class="detail-body">
                                <div class="container detail-grid">
                                    <div class="detail-main">
                                        <div class="property-gallery">
                                            <Suspense fallback=|| view! { <div class="detail-gallery-loading" aria-label="Loading property photos"></div> }>
                                                {move || match gallery_images.get() {
                                                    Some(Ok(images)) => view! {
                                                        <PropertyMediaViewer
                                                            images=merge_photo_urls(images, &photo_urls)
                                                            title=title.clone()
                                                            address=media_address.clone()
                                                            cover_image=image.clone()
                                                            tours=media_tours.clone()
                                                        />
                                                    }.into_any(),
                                                    _ => view! {
                                                        <PropertyMediaViewer
                                                            images=merge_photo_urls(Vec::new(), &photo_urls)
                                                            title=title.clone()
                                                            address=media_address.clone()
                                                            cover_image=image.clone()
                                                            tours=media_tours.clone()
                                                        />
                                                    }.into_any(),
                                                }}
                                            </Suspense>
                                        </div>
                                        <div class="detail-stats">
                                            {if property.category != shared::Category::Land && property.bedrooms > 0 { view! { <div><b>{property.bedrooms}</b><span>"Bedrooms"</span></div> }.into_any() } else { ().into_any() }}
                                            {if property.category != shared::Category::Land && property.bathrooms > 0.0 { view! { <div><b>{property.bathrooms}</b><span>"Bathrooms"</span></div> }.into_any() } else { ().into_any() }}
                                            {if property.sqft > 0 { view! { <div><b>{area}</b><span>{if property.category == shared::Category::Land { "Lot size" } else { "Living area" }}</span></div> }.into_any() } else { ().into_any() }}
                                            {property.lot_size_sqft.filter(|value| *value > 0).map(|value| view! {
                                                <div><b>{value.to_string()}</b><span>"Lot size (sq ft)"</span></div>
                                            })}
                                            {property.year_built.filter(|year| *year > 0).map(|year| view! {
                                                <div><b>{year}</b><span>"Year built"</span></div>
                                            })}
                                        </div>
                                        <h2>"About this property"</h2>
                                        <p>{property.description}</p>
                                        {
                                            let (grouped_features, general_features) = group_property_features(&property.features);
                                            if grouped_features.is_empty() && general_features.is_empty() {
                                                ().into_any()
                                            } else {
                                            view! {
                                                <div class="property-features">
                                                    {grouped_features.into_iter().map(|(heading, values)| view! {
                                                        <section class="property-detail-group">
                                                            <h3>{heading}</h3>
                                                            <ul>{values.into_iter().map(|value| view! { <li>{value}</li> }).collect_view()}</ul>
                                                        </section>
                                                    }).collect_view()}
                                                    {(!general_features.is_empty()).then(|| view! {
                                                        <section class="property-detail-group">
                                                            <h3>"Property features"</h3>
                                                            <ul>{general_features.into_iter().map(|value| view! { <li>{value}</li> }).collect_view()}</ul>
                                                        </section>
                                                    })}
                                                </div>
                                            }.into_any()
                                            }
                                        }
                                        <p class="property-address">{format!("{}, {}, CA {}", property.address, property.city, property.postal_code)}</p>
                                        <PropertyInsightsCard price=property.price/>
                                        <PropertyNeighborhoodSection
                                            city=property.city.clone()
                                            postal_code=property.postal_code.clone()
                                        />
                                    </div>
                                    <aside class="detail-side">
                                        <div class="detail-price">{if property.price > 0 { format_price(property.price) } else { "Contact for price".to_owned() }}</div>
                                        <img
                                            class="detail-agent-photo"
                                            src="/brand/agent-portrait.jpg"
                                            alt=format!("Portrait of {}", brand::AGENT_NAME)
                                            loading="lazy"
                                        />
                                        <p>"A private tour is the best way to experience this home."</p>
                                        <p class="detail-agent-credentials">
                                            {brand::AGENT_NAME}
                                            <br/>
                                            {format!("California REALTOR® · DRE# {}", brand::AGENT_DRE)}
                                            <br/>
                                            {brand::BROKERAGE_NAME}
                                        </p>
                                        <button class="favorite-toggle detail-favorite" type="button" data-favorite-id=id aria-label="Save property" aria-pressed="false">"♡ Save"</button>
                                        <button class="detail-share" type="button" data-share-property>"Share property"</button>
                                        <a class="hero-button" href="#showing-request">"Schedule a Private Tour"</a>
                                        <a class="side-link" href=email>"Email about this property"</a>
                                        <a class="side-link" href=format!("tel:{}", brand::PHONE_LINK)>"Call "{brand::PHONE_DISPLAY}</a>
                                        <a class="side-link" href=brand::WHATSAPP_LINK target="_blank" rel="noopener noreferrer">"Message on WhatsApp"</a>
                                        <div class="detail-side-scheduler" id="showing-request">
                                            <p class="property-analysis-eyebrow">"PRIVATE TOUR SCHEDULER"</p>
                                            <h2>"Experience this home."</h2>
                                            <p>"Choose how you would like to tour and share a preferred date and time."</p>
                                            <ContactForm listing_id=id/>
                                        </div>
                                    </aside>
                                    <div class="detail-calculator">
                                        <PropertyPaymentCard price=property.price/>
                                    </div>
                                </div>
                            </section>
                            <nav class="property-mobile-actions" aria-label="Property contact actions">
                                <a class="property-mobile-contact" href=format!("tel:{}", brand::PHONE_LINK)>
                                    "Contact Najaf"
                                </a>
                                <a class="property-mobile-tour" href="#showing-request">
                                    "Request a Tour"
                                </a>
                            </nav>
                        }.into_any()
                    }
                    Some(Ok(None)) => {
                        #[cfg(feature = "ssr")]
                        set_response_status(axum::http::StatusCode::NOT_FOUND);
                        view! {
                            <Meta name="robots" content="noindex, nofollow"/>
                            <section class="listings-content">
                                <div class="container listings-empty-state">
                                    <span class="not-found-code">"404"</span>
                                    <h1>"Property Not Found"</h1>
                                    <p>"This property may have been sold or removed."</p>
                                    <a href="/properties" class="hero-button">"Browse All Properties"</a>
                                </div>
                            </section>
                        }.into_any()
                    },
                    Some(Err(_)) => {
                        #[cfg(feature = "ssr")]
                        set_response_status(axum::http::StatusCode::INTERNAL_SERVER_ERROR);
                        view! {
                            <Meta name="robots" content="noindex, nofollow"/>
                            <section class="listings-content">
                                <div class="container listings-empty-state">
                                    <h1>"We couldn't load this property"</h1>
                                    <p>"Please try again, or browse all available properties."</p>
                                    <a href="/properties" class="hero-button">"Browse All Properties"</a>
                                </div>
                            </section>
                        }.into_any()
                    },
                    None => ().into_any(),
                }}
            </Suspense>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::{group_property_features, property_photo_urls, property_tour_embeds, tour_embed};

    #[test]
    fn groups_labeled_details_and_omits_empty_or_negative_values() {
        let (groups, general) = group_property_features(
            "Exterior Details: Detached garage\nUtilities: No\nSchool Details: Nearby schools\nCommunity Information: N/A\nPool",
        );

        assert_eq!(
            groups,
            vec![
                (
                    "Exterior Details".to_owned(),
                    vec!["Detached garage".to_owned()]
                ),
                (
                    "School Details".to_owned(),
                    vec!["Nearby schools".to_owned()]
                ),
            ]
        );
        assert_eq!(general, vec!["Pool"]);
    }

    #[test]
    fn leaves_unrecognized_feature_text_in_the_general_group() {
        let (groups, general) = group_property_features("Solar; Garden; HOA: none");

        assert!(groups.is_empty());
        assert_eq!(general, vec!["Solar", "Garden"]);
    }

    #[test]
    fn accepts_secure_supported_tour_urls_and_ignores_unsafe_urls() {
        assert_eq!(
            tour_embed("https://youtu.be/AbC_123"),
            Some((
                "https://www.youtube-nocookie.com/embed/AbC_123".to_owned(),
                false
            ))
        );
        assert_eq!(
            tour_embed("https://cdn.example.com/home.mp4"),
            Some(("https://cdn.example.com/home.mp4".to_owned(), true))
        );
        assert_eq!(tour_embed("javascript:alert(1)"), None);
    }

    #[test]
    fn supports_multiple_property_photos_and_video_tours() {
        assert_eq!(
            property_photo_urls(
                "Photo URL: https://cdn.example.com/front.webp\nGallery Photo: https://cdn.example.com/kitchen.webp"
            ),
            vec![
                "https://cdn.example.com/front.webp",
                "https://cdn.example.com/kitchen.webp"
            ]
        );
        assert_eq!(
            property_tour_embeds(
                "Video Tour: https://youtu.be/AbC_123\nVirtual Tour: https://cdn.example.com/home.mp4"
            ),
            vec![
                (
                    "https://www.youtube-nocookie.com/embed/AbC_123".to_owned(),
                    false
                ),
                ("https://cdn.example.com/home.mp4".to_owned(), true)
            ]
        );
    }

    #[test]
    fn omits_media_urls_from_public_feature_lists() {
        let (groups, general) = group_property_features(
            "Solar panels\nPhoto URL: https://cdn.example.com/home.webp\nVideo Tour: https://cdn.example.com/home.mp4",
        );
        assert!(groups.is_empty());
        assert_eq!(general, vec!["Solar panels"]);
    }
}
