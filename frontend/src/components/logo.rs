use crate::brand;
use leptos::prelude::*;

#[component]
pub fn Logo() -> impl IntoView {
    view! {
        <span class="brand-lockup brand-logo-lockup" aria-label=brand::NAME>
            <img
                src="/brand/exp-logo-transparent.png"
                alt="eXp Realty"
                class="brand-logo-img"
                width="993"
                height="540"
                loading="eager"
                decoding="async"
            />
            <span class="brand-lockup-copy">
                <span class="brand-name">"NAJAF ALI AHMADI"</span>
                <span class="brand-tagline">"CALIFORNIA HOMES"</span>
            </span>
        </span>
    }
}
