pub const NAME: &str = "Najaf Ali Ahmadi Homes";
pub const WORDMARK: &str = "NAJAF ALI AHMADI";
pub const TAGLINE: &str = "HOMES";
pub const AGENT_NAME: &str = "Najaf Ali Ahmadi";
pub const SERVICE_AREAS: [&str; 8] = [
    "Sacramento, CA",
    "Elk Grove, CA",
    "Roseville, CA",
    "Folsom, CA",
    "Lincoln, CA",
    "Rocklin, CA",
    "Antelope, CA",
    "Rancho Cordova, CA",
];
pub const AGENT_CREDENTIAL: &str = "REALTOR®";
pub const BROKERAGE_NAME: &str = "eXp Realty of California Inc";
pub const BROKER_DRE: Option<&str> = Some("01878277");
pub const OFFICE_ADDRESS: Option<&str> = Some("915 Highland Pointe Dr #250, Roseville, CA 95678");
pub const SITE_DESCRIPTION: &str =
    "Discover California homes with real estate agent Najaf Ali Ahmadi.";
pub const COPYRIGHT: &str = "© 2026 Najaf Ali Ahmadi Homes. All rights reserved.";
pub const PHONE_DISPLAY: &str = "(916) 886-3971";
pub const PHONE_LINK: &str = "+19168863971";
pub const WHATSAPP_LINK: &str = "https://wa.me/19168863971";
pub const EMAIL: &str = "Homes.ahmadi@gmail.com";
pub const WEBSITE_DOMAIN: Option<&str> = option_env!("WEBSITE_DOMAIN");
pub const AGENT_DRE: &str = "02391569";
pub const DRE_NUMBER: &str = AGENT_DRE;
pub const AGENT_LICENSE_LINE: &str = "DRE# 02391569 / CalDRE# 02391569";
pub const AGENT_IDENTITY_LINE: &str =
    "Najaf Ali Ahmadi · REALTOR® · DRE# 02391569 / CalDRE# 02391569 · eXp Realty of California Inc";
pub const HAS_EQUAL_HOUSING_LOGO: bool = cfg!(has_equal_housing_logo);
pub const TCPA_NOTICE: &str = "I agree to receive calls and texts from Najaf Ali Ahmadi, REALTOR®, DRE# 02391569 / CalDRE# 02391569, with eXp Realty of California Inc at (916) 886-3971 about my inquiry. Consent is not a condition of purchase. Message and data rates may apply; reply STOP to opt out.";
pub const PUBLIC_BASE_URL: Option<&str> = option_env!("PUBLIC_BASE_URL");

pub fn canonical_url(path: &str) -> Option<String> {
    let origin = PUBLIC_BASE_URL
        .filter(|value| !value.trim().is_empty())
        .or_else(|| WEBSITE_DOMAIN.filter(|value| !value.trim().is_empty()))?;
    let origin = origin.trim_end_matches('/');
    let origin = if origin.starts_with("https://") || origin.starts_with("http://") {
        origin.to_owned()
    } else {
        format!("https://{origin}")
    };
    Some(format!("{origin}/{}", path.trim_start_matches('/')))
}

pub fn json_ld(data: serde_json::Value) -> String {
    data.to_string()
        .replace('<', "\\u003c")
        .replace('>', "\\u003e")
        .replace('&', "\\u0026")
}

pub fn agent_json_ld() -> String {
    let mut data = serde_json::Map::new();
    data.insert(
        "@context".to_owned(),
        serde_json::json!("https://schema.org"),
    );
    data.insert("@type".to_owned(), serde_json::json!("RealEstateAgent"));
    data.insert("name".to_owned(), serde_json::json!(AGENT_NAME));
    data.insert(
        "email".to_owned(),
        serde_json::json!(format!("mailto:{EMAIL}")),
    );
    data.insert("telephone".to_owned(), serde_json::json!(PHONE_LINK));
    data.insert(
        "identifier".to_owned(),
        serde_json::json!(format!("CalDRE# {AGENT_DRE}")),
    );
    data.insert(
        "worksFor".to_owned(),
        serde_json::json!({
            "@type": "Organization",
            "name": BROKERAGE_NAME
        }),
    );
    if let Some(url) = canonical_url("/") {
        data.insert("url".to_owned(), serde_json::json!(url));
    }
    if let Some(image) = canonical_url("/brand/agent-portrait.jpg") {
        data.insert("image".to_owned(), serde_json::json!(image));
    }
    if let Some(address) = OFFICE_ADDRESS {
        data.insert(
            "address".to_owned(),
            serde_json::json!({
                "@type": "PostalAddress",
                "streetAddress": address,
                "addressLocality": "Roseville",
                "addressRegion": "CA",
                "postalCode": "95678",
                "addressCountry": "US"
            }),
        );
    }
    data.insert("areaServed".to_owned(), serde_json::json!(SERVICE_AREAS));
    json_ld(serde_json::Value::Object(data))
}
