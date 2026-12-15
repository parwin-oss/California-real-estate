use leptos::prelude::*;
use leptos_meta::{HashedStylesheet, MetaTags};
#[cfg(feature = "ssr")]
use std::sync::OnceLock;

use crate::app::App;

#[cfg(feature = "ssr")]
#[derive(Default)]
struct OptionalHeadIntegrations {
    google_site_verification: Option<String>,
    ga_measurement_id: Option<String>,
    clarity_project_id: Option<String>,
}

#[cfg(feature = "ssr")]
fn valid_integration_id(value: String) -> Option<String> {
    let value = value.trim();
    (!value.is_empty()
        && value
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_')))
    .then(|| value.to_owned())
}

#[cfg(feature = "ssr")]
fn optional_head_integrations() -> &'static OptionalHeadIntegrations {
    static INTEGRATIONS: OnceLock<OptionalHeadIntegrations> = OnceLock::new();
    INTEGRATIONS.get_or_init(|| OptionalHeadIntegrations {
        google_site_verification: std::env::var("GOOGLE_SITE_VERIFICATION")
            .ok()
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty()),
        ga_measurement_id: std::env::var("GA_MEASUREMENT_ID")
            .ok()
            .and_then(valid_integration_id),
        clarity_project_id: std::env::var("CLARITY_PROJECT_ID")
            .ok()
            .and_then(valid_integration_id),
    })
}

#[cfg(feature = "ssr")]
fn optional_head_tags() -> impl IntoView {
    let integrations = optional_head_integrations();
    view! {
        {integrations.google_site_verification.as_ref().map(|value| view! {
            <meta name="google-site-verification" content=value.clone()/>
        })}
        {integrations.ga_measurement_id.as_ref().map(|id| {
            let source = format!("https://www.googletagmanager.com/gtag/js?id={id}");
            let initialization = format!(
                "window.dataLayer=window.dataLayer||[];function gtag(){{dataLayer.push(arguments);}}gtag('js',new Date());gtag('config','{id}');"
            );
            view! {
                <script async src=source></script>
                <script inner_html=initialization></script>
            }
        })}
        {integrations.clarity_project_id.as_ref().map(|id| {
            let initialization = format!(
                "(function(c,l,a,r,i,t,y){{c[a]=c[a]||function(){{(c[a].q=c[a].q||[]).push(arguments)}};t=l.createElement(r);t.async=1;t.src='https://www.clarity.ms/tag/'+i;y=l.getElementsByTagName(r)[0];y.parentNode.insertBefore(t,y);}})(window,document,'clarity','script','{id}');"
            );
            view! { <script inner_html=initialization></script> }
        })}
    }
}

#[cfg(not(feature = "ssr"))]
fn optional_head_tags() -> impl IntoView {
    ()
}

pub fn shell(options: LeptosOptions) -> impl IntoView {
    view! {
    <!DOCTYPE html>
    <html lang="en">
    <head>
    <meta charset="utf-8"/>
    <meta name="viewport" content="width=device-width, initial-scale=1"/>
    <meta name="theme-color" content="#181A1D"/>

    <title>"Najaf Ali Ahmadi Homes | California Real Estate"</title>
    <meta
    name="description"
    content="Discover homes and real estate across Sacramento, Roseville and surrounding communities with Najaf Ali Ahmadi."
    />
    {optional_head_tags()}

    <link rel="icon" type="image/svg+xml" href="/favicon.svg"/>
    <HashedStylesheet options=options.clone()/>
    <AutoReload options=options.clone()/>
    <HydrationScripts options=options.clone()/>
    <script src="/favorites.js" defer></script>
    <script src="/calculator.js" defer></script>
    <script src="/property-map.js" defer></script>

    <MetaTags/>
    </head>

    <body>
    <App/>
    </body>
    </html>
    }
}
