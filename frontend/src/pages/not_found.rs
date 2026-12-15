use leptos::prelude::*;
use leptos_meta::{Meta, Title};

#[cfg(feature = "ssr")]
fn set_not_found_status() {
    if let Some(options) = use_context::<leptos_axum::ResponseOptions>() {
        options.set_status(axum::http::StatusCode::NOT_FOUND);
    }
}

#[component]
pub fn NotFoundPage() -> impl IntoView {
    #[cfg(feature = "ssr")]
    set_not_found_status();

    view! {
    <Title text="Page Not Found | Najaf Ali Ahmadi Homes"/>
    <Meta name="robots" content="noindex, nofollow"/>
    <main class="not-found-page">
    <div class="container not-found-content">
    <span class="not-found-code">"404"</span>

    <h1>"Page Not Found"</h1>

    <p>
"The page you are looking for does not exist
or may have been moved."
    </p>

    <a href="/" class="not-found-button">
    "Back to Homepage"
    </a>
    </div>
    </main>
    }
}
