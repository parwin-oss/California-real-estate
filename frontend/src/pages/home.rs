use leptos::prelude::*;
use leptos_meta::{Link as CanonicalLink, Meta, Title};

use crate::{
    brand,
    components::{
        contact_form::ContactForm, listings_card::ListingCard,
        mortgage_calculator::MortgageCalculator, search_box::SearchBox,
    },
    server_fns::{public_testimonials, recently_sold_properties, search_properties},
};
use shared::{format::format_price, listing::ListingFilter};

#[component]
fn ClientExperienceShowcase() -> impl IntoView {
    view! {
        <div class="client-experience-grid">
            <article class="client-experience-card">
                <span class="client-experience-number">"01"</span>
                <h3>"A plan that starts with you"</h3>
                <p>"Talk through your priorities, timing, and questions before deciding on a next step."</p>
            </article>
            <article class="client-experience-card">
                <span class="client-experience-number">"02"</span>
                <h3>"Local context, clearly explained"</h3>
                <p>"Explore Greater Sacramento and Placer County communities with practical, property-specific guidance."</p>
            </article>
            <article class="client-experience-card">
                <span class="client-experience-number">"03"</span>
                <h3>"Steady support through the details"</h3>
                <p>"Get thoughtful communication from the first conversation through the decisions involved in your move."</p>
            </article>
        </div>
    }
}

#[component]
pub fn HomePage() -> impl IntoView {
    let selected_topic = RwSignal::new(String::new());
    let featured_properties = Resource::new(
        || (),
        |_| async move {
            search_properties(ListingFilter {
                page: 1,
                per_page: 100,
                ..ListingFilter::default()
            })
            .await
        },
    );
    let recently_sold = Resource::new(|| (), |_| async move { recently_sold_properties().await });
    let testimonials = Resource::new(|| (), |_| async move { public_testimonials().await });

    view! {
        <Title text=format!("{} | California Real Estate", brand::NAME)/>
        <Meta name="description" content=brand::SITE_DESCRIPTION/>
        {brand::canonical_url("/").map(|url| view! { <CanonicalLink rel="canonical" href=url/> })}
        <Meta property="og:type" content="website"/>
        <Meta property="og:site_name" content=brand::NAME/>
        <Meta property="og:title" content=format!("{} | California Real Estate", brand::NAME)/>
        <Meta property="og:description" content=brand::SITE_DESCRIPTION/>
        {brand::canonical_url("/").map(|url| view! { <Meta property="og:url" content=url/> })}
        {brand::canonical_url("/brand/california-home-showcase.jpg").map(|url| view! {
            <Meta property="og:image" content=url/>
        })}
        <Meta name="twitter:card" content="summary_large_image"/>
        <Meta name="twitter:title" content=format!("{} | California Real Estate", brand::NAME)/>
        <Meta name="twitter:description" content=brand::SITE_DESCRIPTION/>
        <script type="application/ld+json" inner_html=brand::agent_json_ld()></script>

        <div class="home-page">
            <section
                class="home-hero home-hero-with-background"
                style="--home-hero-background: url('/brand/california-home-showcase.jpg')"
                aria-labelledby="home-title"
            >
                <div class="container">
                    <div class="home-hero-wrapper">
                        <div class="home-hero-content">
                            <p class="home-eyebrow">"THE AHMADI STANDARD · CALIFORNIA REAL ESTATE"</p>
                            <h1 id="home-title">"A more thoughtful way to find home."</h1>
                            <p class="home-intro">
                                "An elevated, personally guided real estate experience with "
                                {brand::AGENT_NAME}
                                "—rooted in clear counsel, thoughtful detail, and your goals."
                            </p>
                            <p class="home-advisor-proof">
                                {format!("CalDRE# {} · {}", brand::AGENT_DRE, brand::BROKERAGE_NAME)}
                            </p>
                            <nav class="home-actions" aria-label="Real estate services">
                                <a class="home-action home-action-primary" href="/properties">"Explore Properties"</a>
                                <a class="home-action home-action-secondary" href="#consultation">"Book a Free Consultation"</a>
                            </nav>
                        </div>
                    </div>
                </div>
            </section>

            <section class="home-search-section" id="property-search" aria-label="Search properties">
                <div class="container">
                    <div class="home-search-wrap">
                        <SearchBox home=true/>
                    </div>
                </div>
            </section>

            <section class="home-section home-categories" aria-labelledby="categories-title">
                <div class="container">
                    <div class="home-section-heading">
                        <p class="home-section-eyebrow">"EXPLORE BY PROPERTY TYPE"</p>
                        <h2 id="categories-title">"A place for every next step."</h2>
                    </div>
                    <div class="home-category-grid">
                        <a class="home-category-card" href="/properties?category=houses">
                            <span class="home-category-number">"01"</span>
                            <h3>"Single Family"</h3>
                            <span class="home-category-link">"Explore single-family homes →"</span>
                        </a>
                        <a class="home-category-card" href="/properties?category=multi-family">
                            <span class="home-category-number">"02"</span>
                            <h3>"Apartments"</h3>
                            <span class="home-category-link">"Explore apartments →"</span>
                        </a>
                        <a class="home-category-card" href="/properties?category=condos">
                            <span class="home-category-number">"03"</span>
                            <h3>"Condos"</h3>
                            <span class="home-category-link">"Explore condos →"</span>
                        </a>
                        <a class="home-category-card" href="/properties?category=land">
                            <span class="home-category-number">"04"</span>
                            <h3>"Land"</h3>
                            <span class="home-category-link">"Explore land →"</span>
                        </a>
                    </div>
                </div>
            </section>

            <section class="home-section home-specialties" id="specialties" aria-labelledby="specialties-title">
                <div class="container">
                    <div class="home-section-heading">
                        <p class="home-section-eyebrow">"PERSONAL GUIDANCE FOR YOUR NEXT MOVE"</p>
                        <h2 id="specialties-title">"Real estate, centered on you."</h2>
                        <p>"Choose a place to start. Your selection will be included with your consultation request."</p>
                    </div>
                    <div class="specialty-grid">
                        {[
                            "First-Time Home Buyers",
                            "Luxury & Move-Up Homes",
                            "Relocation Assistance",
                            "Investment Properties",
                            "Seller Representation",
                            "New Construction",
                        ].into_iter().map(|topic| {
                            view! {
                                <a
                                    class="specialty-card"
                                    href="#consultation"
                                    on:click=move |_| selected_topic.set(topic.to_owned())
                                >
                                    <span>{topic}</span>
                                    <span class="specialty-card-arrow" aria-hidden="true">"↗"</span>
                                </a>
                            }
                        }).collect_view()}
                    </div>
                </div>
            </section>

            <section class="home-section home-advisor-preview" aria-labelledby="home-advisor-title">
                <div class="container">
                    <div class="credentials-advantage-grid">
                        <article class="credentials-card" aria-labelledby="home-advisor-title">
                            <p class="home-section-eyebrow">"CREDENTIALS & BROKERAGE"</p>
                            <h2 id="home-advisor-title">"Najaf Ali Ahmadi"</h2>
                            <p class="advisor-profile-license">{format!("California REALTOR® · CalDRE# {}", brand::AGENT_DRE)}</p>
                            <p class="advisor-profile-brokerage">{brand::BROKERAGE_NAME}</p>
                            <ul class="credential-list">
                                <li>"Greater Sacramento & Placer County Market Specialist"</li>
                            </ul>
                            <div class="advisor-stats-grid" aria-label="Advisor facts">
                                <div><span>"License"</span><strong>{format!("CalDRE# {}", brand::AGENT_DRE)}</strong></div>
                                <div><span>"Brokerage"</span><strong>"eXp Realty"</strong></div>
                                <div>
                                    <span>"Direct contact"</span>
                                    <a href=format!("tel:{}", brand::PHONE_LINK)>{brand::PHONE_DISPLAY}</a>
                                </div>
                            </div>
                            <a class="home-text-link" href="/about">"Meet Najaf →"</a>
                        </article>
                        <article class="advisor-advantage-card" aria-labelledby="advisor-advantage-title">
                            <p class="home-section-eyebrow">"A PERSON, NOT A SALES PITCH"</p>
                            <h2 id="advisor-advantage-title">"Why Work With Najaf Ali Ahmadi?"</h2>
                            <p>"Clear communication, thoughtful guidance, and local perspective—tailored to your goals at every step."</p>
                            <p>"Serving Greater Sacramento and Roseville-area communities in English, Dari, Farsi, and Pashto."</p>
                            <a class="home-action home-action-primary" href="#consultation">"Talk through your plans"</a>
                        </article>
                    </div>
                </div>
            </section>

            <section class="home-section home-featured" id="featured" aria-labelledby="featured-title">
                <div class="container">
                    <div class="home-section-heading home-section-heading-row">
                        <div>
                            <p class="home-section-eyebrow">"SELECTED LISTINGS"</p>
                            <h2 id="featured-title">"Featured properties"</h2>
                            <p>"A considered selection of homes and properties."</p>
                        </div>
                        <a class="home-text-link" href="/properties">"View all properties →"</a>
                    </div>
                    <Suspense fallback=|| view! {
                        <div class="featured-discovery-panel" aria-live="polite">
                            <div>
                                <p class="home-section-eyebrow">"A PERSONAL SEARCH STARTS HERE"</p>
                                <h3>"Discover homes across Greater Sacramento."</h3>
                                <p>"Browse current properties or share your plans with Najaf for tailored local guidance."</p>
                            </div>
                            <div class="featured-discovery-actions">
                                <a class="home-action home-action-primary" href="/properties">"Explore Properties"</a>
                                <a class="home-text-link" href="#consultation">"Talk with Najaf →"</a>
                            </div>
                        </div>
                    }>
                        {move || match featured_properties.get() {
                            Some(Ok(page)) => {
                                let featured = page.items
                                    .iter()
                                    .filter(|listing| listing.is_featured)
                                    .take(3)
                                    .cloned()
                                    .collect::<Vec<_>>();
                                let selected = if featured.is_empty() {
                                    page.items.into_iter().take(3).collect::<Vec<_>>()
                                } else {
                                    featured
                                };
                                if selected.is_empty() {
                                    view! {
                                        <div class="featured-discovery-panel">
                                            <div>
                                                <p class="home-section-eyebrow">"YOUR NEXT MOVE, PERSONALLY GUIDED"</p>
                                                <h3>"Find a home that feels like yours."</h3>
                                                <p>"Browse current Greater Sacramento listings or tell Najaf what you have in mind for a personalized search."</p>
                                            </div>
                                            <div class="featured-discovery-actions">
                                                <a class="home-action home-action-primary" href="/properties">"Explore Properties"</a>
                                                <a class="home-text-link" href="#consultation">"Talk with Najaf →"</a>
                                            </div>
                                        </div>
                                    }.into_any()
                                } else {
                                    view! {
                                        <div class="listing-grid home-featured-grid">
                                            {selected.into_iter().map(|listing| {
                                                let href = format!("/listing/{}", listing.slug);
                                                let price = if listing.price > 0 {
                                                    format_price(listing.price)
                                                } else {
                                                    "Contact for price".to_owned()
                                                };
                                                view! {
                                                    <ListingCard
                                                        property_id=listing.id
                                                        title=listing.title
                                                        city=format!("{}, {}", listing.city, listing.state)
                                                        address=listing.address
                                                        category=listing.category.label().to_owned()
                                                        price
                                                        href
                                                        image_url=listing.cover_image_url
                                                        sample=listing.is_demo
                                                        bedrooms=(listing.bedrooms > 0).then_some(listing.bedrooms)
                                                        bathrooms=(listing.bathrooms > 0.0).then_some(listing.bathrooms.round() as i32)
                                                        area_sqft=(listing.sqft > 0).then_some(i64::from(listing.sqft))
                                                        featured=true
                                                    />
                                                }
                                            }).collect_view()}
                                        </div>
                                    }.into_any()
                                }
                            }
                            Some(Err(_)) => view! {
                                <div class="featured-discovery-panel" role="status">
                                    <div>
                                        <p class="home-section-eyebrow">"LOCAL GUIDANCE, PERSONALLY OFFERED"</p>
                                        <h3>"Let's find the right home for your next chapter."</h3>
                                        <p>"Property listings are temporarily unavailable. Contact Najaf for current availability or a personalized search."</p>
                                    </div>
                                    <div class="featured-discovery-actions">
                                        <a class="home-action home-action-primary" href="#consultation">"Talk with Najaf"</a>
                                        <a class="home-text-link" href="/properties">"Try listings again →"</a>
                                    </div>
                                </div>
                            }.into_any(),
                            None => ().into_any(),
                        }}
                    </Suspense>
                </div>
            </section>

            <section class="home-section home-recently-sold" aria-labelledby="recently-sold-title">
                <div class="container">
                    <div class="home-section-heading home-section-heading-row">
                        <div>
                            <p class="home-section-eyebrow">"PROVEN THROUGH PERSONAL SERVICE"</p>
                            <h2 id="recently-sold-title">"Recently sold"</h2>
                            <p>"A record of completed transactions, shared with care and respect for client privacy."</p>
                        </div>
                        <a class="home-text-link" href="/contact">"Discuss your property goals →"</a>
                    </div>
                    <Suspense fallback=|| view! { <p class="data-loading">"Loading recent closings…"</p> }>
                        {move || match recently_sold.get() {
                            Some(Ok(properties)) if !properties.is_empty() => view! {
                                <div class="recently-sold-grid">
                                    {properties.into_iter().map(|listing| {
                                        let href = format!("/listing/{}", listing.slug);
                                        let display_price = if listing.price > 0 {
                                            format_price(listing.price)
                                        } else {
                                            "Price not published".to_owned()
                                        };
                                        let image_url = listing.cover_image_url.clone();
                                        let title = listing.title.clone();
                                        view! {
                                            <article class="recently-sold-card">
                                                <a class="recently-sold-image" href=href.clone() aria-label=format!("View sold property: {title}")>
                                                    {image_url.map(|url| view! {
                                                        <img src=url alt=title.clone() loading="lazy" decoding="async"/>
                                                    })}
                                                    <span class="sold-badge">"SOLD"</span>
                                                </a>
                                                <div class="recently-sold-copy">
                                                    <p>{format!("{}, {}", listing.city, listing.state)}</p>
                                                    <h3>{title}</h3>
                                                    <strong>{display_price}</strong>
                                                    <a class="home-text-link" href=href>"View closing →"</a>
                                                </div>
                                            </article>
                                        }
                                    }).collect_view()}
                                </div>
                            }.into_any(),
                            Some(Ok(_)) => view! {
                                <div class="sold-empty-state">
                                    <p class="home-section-eyebrow">"A TRACK RECORD BUILT ONE HOME AT A TIME"</p>
                                    <h3>"Your next chapter deserves a thoughtful plan."</h3>
                                    <p>"Ask Najaf about recent Greater Sacramento and Placer County market activity and the right strategy for your move."</p>
                                    <a class="home-action home-action-primary" href="/contact">"Start a private conversation"</a>
                                </div>
                            }.into_any(),
                            Some(Err(_)) => view! {
                                <div class="sold-empty-state" role="status">
                                    <p>"Recent closing information is temporarily unavailable."</p>
                                    <a class="home-text-link" href="/contact">"Contact Najaf for current market context →"</a>
                                </div>
                            }.into_any(),
                            None => ().into_any(),
                        }}
                    </Suspense>
                </div>
            </section>

            <section class="home-section home-areas" id="areas" aria-labelledby="areas-title">
                <div class="container">
                    <div class="home-section-heading">
                        <p class="home-section-eyebrow">"LOCAL KNOWLEDGE, PERSONAL SERVICE"</p>
                        <h2 id="areas-title">"Service areas"</h2>
                        <p>"Rooted in Roseville and serving the communities of the greater Sacramento region."</p>
                    </div>
                    <div class="home-area-list">
                        {brand::SERVICE_AREAS.iter().map(|area| {
                            let city = area.trim_end_matches(", CA").replace(' ', "%20");
                            let href = format!("/properties?city={city}");
                            view! {
                                <a class="home-area-chip" href=href>
                                    <span>{*area}</span>
                                    <span aria-hidden="true">"↗"</span>
                                </a>
                            }
                        }).collect_view()}
                    </div>
                    <p class="home-office-note">
                        <strong>"Primary office · Roseville"</strong>
                        <span>{brand::OFFICE_ADDRESS.unwrap_or_default()}</span>
                    </p>
                </div>
            </section>

            <section class="home-section home-faq" id="questions" aria-labelledby="questions-title">
                <div class="container">
                    <div class="home-section-heading">
                        <p class="home-section-eyebrow">"QUICK QUESTIONS, STRAIGHT ANSWERS"</p>
                        <h2 id="questions-title">"A few things you may be wondering."</h2>
                    </div>
                    <div class="faq-list">
                        <details class="faq-item">
                            <summary>"Which areas do you serve?"</summary>
                            <p>"Najaf serves Sacramento, Roseville, Elk Grove, Folsom, Rocklin, Lincoln, Antelope, and Rancho Cordova, along with nearby Greater Sacramento and Placer County communities."</p>
                        </details>
                        <details class="faq-item">
                            <summary>"What is included in a free seller consultation?"</summary>
                            <p>"It is a chance to discuss your goals, timing, property, and questions about selling. You can also request a comparative market analysis; the conversation is tailored to your situation and is not an obligation to list."</p>
                        </details>
                        <details class="faq-item">
                            <summary>"How does the 24-hour home evaluation work?"</summary>
                            <p>"Share your property address and relevant details to request a comparative market analysis. Najaf aims to provide the evaluation within 24 hours; the estimate is informational, not an appraisal or guarantee of sale price."</p>
                        </details>
                        <details class="faq-item">
                            <summary>"What should I expect when buying a home?"</summary>
                            <p>"The process typically starts with a conversation about your needs and budget, then home searches and tours, an offer, inspections and other due diligence, and closing. The right sequence and timing depend on the property and your circumstances."</p>
                        </details>
                        <details class="faq-item">
                            <summary>"What are the first steps for financing?"</summary>
                            <p>"Consider speaking with a qualified lender about your budget, loan options, and pre-approval before making offers. A lender can explain rates, costs, and documentation for your circumstances; this is not financial or lending advice."</p>
                        </details>
                    </div>
                </div>
            </section>

            <section class="home-section home-action-section" id="consultation" aria-label="Consultation and home evaluation">
                <div class="container home-action-grid">
                    <article class="consultation-card" aria-labelledby="consultation-title">
                        <p class="home-section-eyebrow">"A CONVERSATION, WITHOUT PRESSURE"</p>
                        <h2 id="consultation-title">"Book a Free Consultation"</h2>
                        <p>"Share what you have in mind. We’ll talk through your goals and a thoughtful next step."</p>
                        <div class="consultation-contact">
                            <a href=format!("tel:{}", brand::PHONE_LINK)>{brand::PHONE_DISPLAY}</a>
                            <span>{brand::OFFICE_ADDRESS.unwrap_or_default()}</span>
                        </div>
                        <ContactForm capture=true selected_topic=selected_topic/>
                    </article>
                    <article class="evaluation-card" aria-labelledby="evaluation-title">
                        <p class="home-section-eyebrow">"A CLEARER VIEW OF YOUR HOME'S VALUE"</p>
                        <h2 id="evaluation-title">"Free Home Evaluation"</h2>
                        <p>
                            "Request a 24-hour comparative market analysis (CMA) grounded in recent local activity and the details of your home."
                        </p>
                        <ContactForm evaluation=true/>
                    </article>
                </div>
            </section>

            <section class="home-section home-testimonials" id="testimonials" aria-labelledby="testimonials-title">
                <div class="container">
                    <div class="home-section-heading">
                        <p class="home-section-eyebrow">"A CLIENT-FIRST APPROACH"</p>
                        <h2 id="testimonials-title">"A more thoughtful real estate experience."</h2>
                    </div>
                    <Suspense fallback=|| view! { <ClientExperienceShowcase/> }>
                        {move || match testimonials.get() {
                            Some(Ok(items)) if items.is_empty() => view! {
                                <ClientExperienceShowcase/>
                            }.into_any(),
                            Some(Ok(items)) => view! {
                                <div class="testimonial-grid">
                                    {items.into_iter().take(3).map(|item| {
                                        let rating = item.rating.map(|rating| rating.clamp(0, 5));
                                        let stars = rating.map(|rating| {
                                            format!("{}{}", "★".repeat(rating as usize), "☆".repeat((5 - rating) as usize))
                                        });
                                        let rating_label = rating.map(|rating| format!("{rating} out of 5 stars"));
                                        let city = item.city.filter(|city| !city.trim().is_empty());
                                        view! {
                                            <article class="testimonial-card">
                                                {stars.map(|stars| view! {
                                                    <p class="testimonial-rating" aria-label=rating_label.clone().unwrap_or_default()>
                                                        {stars}
                                                    </p>
                                                })}
                                                <blockquote>{format!("“{}”", item.text)}</blockquote>
                                                <div class="testimonial-attribution">
                                                    <strong>{item.name}</strong>
                                                    {city.map(|city| view! { <span>{city}</span> })}
                                                </div>
                                            </article>
                                        }
                                    }).collect_view()}
                                </div>
                            }.into_any(),
                            Some(Err(_)) => view! { <ClientExperienceShowcase/> }.into_any(),
                            None => ().into_any(),
                        }}
                    </Suspense>
                </div>
            </section>

            <section class="home-section home-mortgage" id="mortgage" aria-labelledby="mortgage-preview-title">
                <div class="container">
                    <div class="home-section-heading home-section-heading-row">
                        <div>
                            <p class="home-section-eyebrow">"A FIRST LOOK AT THE NUMBERS"</p>
                            <h2 id="mortgage-preview-title">"Estimate your monthly payment."</h2>
                            <p>"Explore principal, interest, taxes, insurance, HOA, and estimated PMI."</p>
                        </div>
                        <a class="home-text-link" href="/mortgage-calculator">"Open full calculator →"</a>
                    </div>
                    <MortgageCalculator initial_price=500_000/>
                    <p class="mortgage-example-note">
                        "This preview starts with an illustrative $500,000 home price; it is not a property listing or loan offer."
                    </p>
                </div>
            </section>
        </div>
    }
}
