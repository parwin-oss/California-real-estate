use leptos::prelude::*;
use leptos_router::components::A;
use leptos_router::hooks::use_location;

use crate::{brand, components::logo::Logo};

#[component]
pub fn Layout(children: Children) -> impl IntoView {
    let location = use_location();
    let home_active = move || location.pathname.get() == "/";
    let properties_active = move || location.pathname.get().starts_with("/properties");
    let (mobile_menu_open, set_mobile_menu_open) = signal(false);

    view! {
        <header class="site-header" class:admin-shell-hidden=move || location.pathname.get().starts_with("/admin")>
            <div class="container header-container">
                <A attr:class="logo" href="/" attr:aria-label=format!("{} home", brand::NAME)>
                    <Logo/>
                </A>

                <nav class="main-nav">
                    <A href="/" attr:aria-current=move || home_active().then_some("page")>"Home"</A>
                    <A href="/properties" attr:aria-current=move || properties_active().then_some("page")>"Properties"</A>
                    <A href="/buyers">"Buy"</A>
                    <A href="/sellers">"Sell"</A>
                    <A href="/about">"About"</A>
                    <A href="/mortgage-calculator">"Mortgage"</A>
                    <A href="/contact">"Contact"</A>
                    <A attr:class="saved-nav-link" href="/properties?saved=1">
                        "Saved "<span id="favorites-count" class="favorites-count" aria-label="Saved properties">"0"</span>
                    </A>
                </nav>

                <div class="mobile-menu">
                    <button
                        class="mobile-menu-button"
                        type="button"
                        aria-expanded=move || mobile_menu_open.get()
                        aria-controls="mobile-navigation"
                        on:click=move |_| set_mobile_menu_open.update(|open| *open = !*open)
                    >
                        {move || if mobile_menu_open.get() { "Close" } else { "Menu" }}
                    </button>
                    <nav
                        id="mobile-navigation"
                        class="mobile-menu-sheet"
                        class:mobile-menu-sheet-open=move || mobile_menu_open.get()
                        aria-label="Mobile navigation"
                        prop:aria-hidden=move || (!mobile_menu_open.get()).to_string()
                    >
                        <A href="/" on:click=move |_| set_mobile_menu_open.set(false)>"Home"</A>
                        <A href="/properties" on:click=move |_| set_mobile_menu_open.set(false)>"Properties"</A>
                        <A href="/about" on:click=move |_| set_mobile_menu_open.set(false)>"About"</A>
                        <A href="/buyers" on:click=move |_| set_mobile_menu_open.set(false)>"Buyers"</A>
                        <A href="/sellers" on:click=move |_| set_mobile_menu_open.set(false)>"Sellers"</A>
                        <A href="/mortgage-calculator" on:click=move |_| set_mobile_menu_open.set(false)>"Mortgage Calculator"</A>
                        <A href="/contact" on:click=move |_| set_mobile_menu_open.set(false)>"Contact"</A>
                        <A href="/properties?saved=1" on:click=move |_| set_mobile_menu_open.set(false)>"Saved properties"</A>
                        <A attr:class="mobile-consultation-link" href="/contact" on:click=move |_| set_mobile_menu_open.set(false)>"Book a consultation"</A>
                        <a class="btn btn-secondary" href=format!("tel:{}", brand::PHONE_LINK)>"Call"</a>
                        <a class="btn btn-secondary" href=brand::WHATSAPP_LINK target="_blank" rel="noopener noreferrer">"WhatsApp"</a>
                        <a class="btn btn-secondary" href=format!("mailto:{}", brand::EMAIL)>"Email"</a>
                    </nav>
                </div>

                <a
                    class="header-cta"
                    href=format!("tel:{}", brand::PHONE_LINK)
                    aria-label=format!("Call Najaf Ali Ahmadi at {}", brand::PHONE_DISPLAY)
                >
                    <span>"Call"</span>
                    <span class="header-phone-number">{brand::PHONE_DISPLAY}</span>
                </a>
            </div>
        </header>

        <main>{children()}</main>

        <a
            class="quick-chat-button"
            class:quick-chat-hidden=move || {
                location.pathname.get().starts_with("/admin") || mobile_menu_open.get()
            }
            href="/#consultation"
            aria-label="Chat with Najaf Ali Ahmadi about real estate"
        >
            <span class="quick-chat-icon" aria-hidden="true">"✦"</span>
            <span>"Chat with us"</span>
        </a>

        <footer class="site-footer" class:admin-shell-hidden=move || location.pathname.get().starts_with("/admin")>
            <div class="container footer-container">
                <div class="footer-identity">
                    <A attr:class="logo" href="/" attr:aria-label=format!("{} home", brand::NAME)>
                        <Logo/>
                    </A>
                    <p>{format!("{}, {}", brand::AGENT_NAME, brand::AGENT_CREDENTIAL)}</p>
                    <p>{format!("CalDRE# {}", brand::AGENT_DRE)}</p>
                    <p>{brand::BROKERAGE_NAME}</p>
                    {brand::BROKER_DRE
                        .filter(|value| !value.trim().is_empty())
                        .map(|value| view! { <p>{format!("Brokerage CA DRE# {}", value)}</p> })}
                    {brand::OFFICE_ADDRESS
                        .filter(|value| !value.trim().is_empty())
                        .map(|value| view! {
                            <p class="footer-office-label">"Roseville Office"</p>
                            <address class="footer-office-address">{value}</address>
                        })}
                    {brand::WEBSITE_DOMAIN
                        .filter(|value| !value.trim().is_empty())
                        .map(|value| view! { <p>{value}</p> })}
                    <div class="footer-document-links">
                        <a href="/guides/buyer-guide.pdf" target="_blank" rel="noopener noreferrer">"Buyer Guide (PDF)"</a>
                        <a href="/guides/seller-guide.pdf" target="_blank" rel="noopener noreferrer">"Seller Guide (PDF)"</a>
                    </div>
                </div>

                <div class="footer-links">
                    <A href="/buyers">"Buyer services"</A>
                    <A href="/sellers">"Seller services"</A>
                    <A href="/about">"About"</A>
                    <A href="/contact">"Contact"</A>
                </div>

                <div class="footer-contact">
                <a href=format!("tel:{}", brand::PHONE_LINK)>{brand::PHONE_DISPLAY}</a>
                <a href=format!("mailto:{}", brand::EMAIL)>{brand::EMAIL}</a>
                    <div class="footer-housing">
                        {if brand::HAS_EQUAL_HOUSING_LOGO {
                            view! {
                                <img
                                    class="optional-brand-asset"
                                    src="/brand/equal-housing.png"
                                    alt="Equal Housing Opportunity"
                                    width="60"
                                    height="60"
                                    loading="lazy"
                                />
                            }.into_any()
                        } else {
                            ().into_any()
                        }}
                        <span>"Equal Housing Opportunity"</span>
                    </div>
                </div>
            </div>

            <section class="footer-service-areas container" aria-labelledby="footer-service-areas-title">
                <h2 id="footer-service-areas-title">"Greater Sacramento & Placer County"</h2>
                <nav aria-label="Service cities">
                    {brand::SERVICE_AREAS.iter().map(|city| {
                        let city_query = city.strip_suffix(", CA").unwrap_or(city).replace(' ', "%20");
                        view! {
                            <a href=format!("/properties?city={city_query}")>{*city}</a>
                        }
                    }).collect_view()}
                </nav>
            </section>

            <div class="footer-bottom">
                <p class="footer-copyright">{brand::COPYRIGHT}</p>
                <p class="footer-idx-disclaimer">
                    "MLS/IDX listing information is provided for personal, non-commercial use only. Information is deemed reliable but not guaranteed, may change without notice, and should be independently verified, including property details, status, measurements, schools, and disclosures. Nothing on this site is an offer to sell or a solicitation to buy real property."
                </p>
            </div>
        </footer>
    }
}
