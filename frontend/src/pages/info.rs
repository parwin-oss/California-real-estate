use leptos::prelude::*;
use leptos_meta::{Link as CanonicalLink, Meta, Title};

use crate::{brand, components::contact_form::ContactForm};

const BUYER_STEPS: [(&str, &str); 4] = [
    (
        "Prepare",
        "Discuss your budget and priorities, and consider getting pre-qualified before beginning the search.",
    ),
    (
        "Search thoughtfully",
        "Refine must-haves and nice-to-haves while reviewing property details, history, comparable sales, and market context.",
    ),
    (
        "View and negotiate",
        "Coordinate property visits, weigh advantages and concerns, and discuss offer price, terms, and contingencies.",
    ),
    (
        "Due diligence through closing",
        "Navigate inspections and other investigations through escrow, closing, and the handover of keys.",
    ),
];

const SELLER_STEPS: [(&str, &str); 4] = [
    (
        "Understand pricing",
        "Use a comparative market analysis and current market context to discuss a pricing strategy. Automated valuation models are estimates, not a substitute for that context.",
    ),
    (
        "Prepare a marketing plan",
        "Select an approach suited to the property; the seller guide describes options such as staging, open houses, virtual tours, mailers, email, and social media.",
    ),
    (
        "Review offers",
        "Consider the benefits, risks, price, and terms of each offer before deciding whether to accept, decline, or counter.",
    ),
    (
        "Work through contingencies",
        "Coordinate with the buyer's inspection, appraisal, and financing contingencies, with guidance through the process.",
    ),
];

fn service_guide(
    title: &'static str,
    description: &'static str,
    steps: &'static [(&'static str, &'static str)],
    guide_href: &'static str,
    guide_label: &'static str,
) -> impl IntoView {
    view! {
        <Title text=format!("{title} | {}", brand::NAME)/>
        <Meta name="description" content=description/>
        {brand::canonical_url(if title == "Buying a Home" { "/buyers" } else { "/sellers" })
            .map(|url| view! { <CanonicalLink rel="canonical" href=url/> })}
        <div class="info-page">
            <section class="info-hero">
                <div class="container">
                    <p class="info-eyebrow">{format!("{} · {}", brand::WORDMARK, brand::TAGLINE)}</p>
                    <h1>{title}</h1>
                    <p>{description}</p>
                </div>
            </section>
            <section class="info-content">
                <div class="container">
                    <div class="info-step-grid">
                        {steps.iter().map(|(heading, text)| view! {
                            <article class="info-step-card">
                                <h2>{*heading}</h2>
                                <p>{*text}</p>
                            </article>
                        }).collect_view()}
                    </div>
                    <p class="info-disclaimer">
                        "Services and compensation are discussed and agreed with the client. Buyer-agent compensation is negotiable; there is no standard compensation."
                    </p>
                    <div class="info-actions">
                        <a class="hero-button" href=guide_href target="_blank" rel="noopener noreferrer">
                            {guide_label}
                        </a>
                        <a class="info-secondary-link" href="/contact">"Discuss your plans with Najaf"</a>
                    </div>
                </div>
            </section>
        </div>
    }
}

#[component]
pub fn BuyerServicesPage() -> impl IntoView {
    service_guide(
        "Buying a Home",
        "Personalized guidance through the California home-buying process, from preparing your priorities to due diligence and closing.",
        &BUYER_STEPS,
        "/guides/buyer-guide.pdf",
        "Read the buyer guide (PDF)",
    )
}

#[component]
pub fn SellerServicesPage() -> impl IntoView {
    service_guide(
        "Selling a Home",
        "A considered approach to pricing, marketing, reviewing offers, and navigating the steps involved in a home sale.",
        &SELLER_STEPS,
        "/guides/seller-guide.pdf",
        "Read the seller guide (PDF)",
    )
}

#[component]
pub fn AboutPage() -> impl IntoView {
    view! {
        <Title text=format!("About {} | California REALTOR®", brand::NAME)/>
        <Meta name="description" content=format!("Learn about {} and real estate services with {}.", brand::AGENT_NAME, brand::NAME)/>
        <Meta name="author" content=brand::AGENT_NAME/>
        <Meta property="og:type" content="website"/>
        <Meta property="og:site_name" content=brand::NAME/>
        <Meta property="og:title" content=format!("About {} | California REALTOR®", brand::NAME)/>
        <Meta property="og:description" content=format!("Learn about {} and real estate services with {}.", brand::AGENT_NAME, brand::NAME)/>
        {brand::canonical_url("/about").map(|url| view! { <Meta property="og:url" content=url/> })}
        {brand::canonical_url("/brand/agent-portrait.jpg").map(|url| view! {
            <Meta property="og:image" content=url/>
        })}
        <Meta name="twitter:card" content="summary_large_image"/>
        <Meta name="twitter:title" content=format!("About {} | California REALTOR®", brand::NAME)/>
        <Meta name="twitter:description" content=format!("Learn about {} and real estate services with {}.", brand::AGENT_NAME, brand::NAME)/>
        {brand::canonical_url("/about").map(|url| view! { <CanonicalLink rel="canonical" href=url/> })}
        <script type="application/ld+json" inner_html=brand::agent_json_ld()></script>
        <div class="info-page">
            <section class="info-hero">
                <div class="container">
                    <h1>"Personal guidance, from search to closing."</h1>
                </div>
            </section>
            <section class="info-content">
                <div class="container about-content">
                    <figure class="about-portrait-frame">
                        <img
                            class="about-portrait"
                            src="/brand/agent-portrait.jpg"
                            alt=format!("Portrait of {}", brand::AGENT_NAME)
                            width="1086"
                            height="1448"
                            loading="lazy"
                            decoding="async"
                        />
                    </figure>
                    <div class="about-copy">
                        <h2>"About "{brand::AGENT_NAME}</h2>
                        <p>{brand::AGENT_CREDENTIAL}</p>
                        <p>{format!("CalDRE# {}", brand::AGENT_DRE)}</p>
                        <p>
                            "I am a dedicated real estate professional serving Sacramento, Roseville, and surrounding communities. Fluent in English, Dari, Farsi, and Pashto, I am committed to providing personalized service and guiding my clients through every step of buying or selling a home. For me, real estate is about more than just buying or selling a property. It's about building lasting relationships, creating opportunities, and helping people find the right place to call home."
                        </p>
                        <p>
                            {format!("Brokerage: {} · CA DRE# {}", brand::BROKERAGE_NAME, brand::BROKER_DRE.unwrap_or(""))}
                        </p>
                        <p>{format!("Serving {}", brand::SERVICE_AREAS.join(" · "))}</p>
                        <p>{brand::OFFICE_ADDRESS.unwrap_or_default()}</p>
                        <div class="about-contact-links">
                            <a href=format!("tel:{}", brand::PHONE_LINK)>{brand::PHONE_DISPLAY}</a>
                            <a href=format!("mailto:{}", brand::EMAIL)>{brand::EMAIL}</a>
                        </div>
                    </div>
                </div>
            </section>
        </div>
    }
}

#[component]
pub fn ContactPage() -> impl IntoView {
    view! {
        <Title text=format!("Contact {} | {}", brand::AGENT_NAME, brand::NAME)/>
        <Meta name="description" content=format!("Contact {} about buying or selling California real estate.", brand::AGENT_NAME)/>
        <Meta name="author" content=brand::AGENT_NAME/>
        <Meta property="og:type" content="website"/>
        <Meta property="og:site_name" content=brand::NAME/>
        <Meta property="og:title" content=format!("Contact {} | {}", brand::AGENT_NAME, brand::NAME)/>
        <Meta property="og:description" content=format!("Contact {} about buying or selling California real estate.", brand::AGENT_NAME)/>
        {brand::canonical_url("/contact").map(|url| view! { <Meta property="og:url" content=url/> })}
        {brand::canonical_url("/brand/california-home-showcase.jpg").map(|url| view! {
            <Meta property="og:image" content=url/>
        })}
        <Meta name="twitter:card" content="summary_large_image"/>
        <Meta name="twitter:title" content=format!("Contact {} | {}", brand::AGENT_NAME, brand::NAME)/>
        <Meta name="twitter:description" content=format!("Contact {} about buying or selling California real estate.", brand::AGENT_NAME)/>
        {brand::canonical_url("/contact").map(|url| view! { <CanonicalLink rel="canonical" href=url/> })}
        <script type="application/ld+json" inner_html=brand::agent_json_ld()></script>
        <div class="info-page">
            <section class="info-hero">
                <div class="container">
                    <p class="info-eyebrow">"LET'S CONNECT"</p>
                    <h1>"Start a conversation."</h1>
                    <p>"Share what you are looking for and Najaf will follow up."</p>
                </div>
            </section>
            <section class="info-content">
                <div class="container contact-page-grid">
                    <div class="contact-page-details">
                        <h2>{brand::AGENT_NAME}</h2>
                        <p>{brand::AGENT_CREDENTIAL}</p>
                        <p>{format!("CalDRE# {}", brand::AGENT_DRE)}</p>
                        <a href=format!("tel:{}", brand::PHONE_LINK)>{brand::PHONE_DISPLAY}</a>
                        <a href=brand::WHATSAPP_LINK target="_blank" rel="noopener noreferrer">"WhatsApp"</a>
                        <a href=format!("mailto:{}", brand::EMAIL)>{brand::EMAIL}</a>
                        <p>
                            {format!("Brokerage: {} · CA DRE# {}", brand::BROKERAGE_NAME, brand::BROKER_DRE.unwrap_or(""))}
                        </p>
                        <p>{brand::OFFICE_ADDRESS.unwrap_or_default()}</p>
                    </div>
                    <div class="contact-page-form">
                        <h2>"How can I help?"</h2>
                        <ContactForm/>
                    </div>
                </div>
            </section>
        </div>
    }
}
