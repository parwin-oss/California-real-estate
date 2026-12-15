use axum::{
    extract::State,
    http::{header, uri::Authority, HeaderMap, HeaderValue, StatusCode, Uri},
    response::{IntoResponse, Response},
};
use shared::listing::ListingFilter;

use crate::state::AppState;

fn public_site_base(headers: &HeaderMap, state: &AppState) -> String {
    public_site_base_from_parts(
        headers,
        state.public_base_url.as_str(),
        state.trust_proxy_headers,
    )
}

fn public_site_base_from_parts(
    headers: &HeaderMap,
    configured: &str,
    trust_proxy_headers: bool,
) -> String {
    let Ok(configured_uri) = configured.parse::<Uri>() else {
        return configured.to_owned();
    };
    let scheme = configured_uri.scheme_str().unwrap_or("https");

    let authority = headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<Authority>().ok())
        .filter(|value| !value.host().is_empty() && !value.as_str().contains('@'));

    let Some(authority) = authority else {
        return configured.to_owned();
    };

    let scheme = if trust_proxy_headers {
        headers
            .get("x-forwarded-proto")
            .and_then(|value| value.to_str().ok())
            .map(str::trim)
            .filter(|value| matches!(*value, "http" | "https"))
            .unwrap_or(scheme)
    } else {
        scheme
    };
    format!("{scheme}://{authority}")
}

fn xml_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

pub async fn robots(State(state): State<AppState>, headers: HeaderMap) -> Response {
    let base_url = public_site_base(&headers, &state);
    let body = format!(
        "User-agent: *\nAllow: /\nDisallow: /admin\nDisallow: /login\nSitemap: {base_url}/sitemap.xml\n"
    );
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        body,
    )
        .into_response()
}

pub async fn sitemap(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, StatusCode> {
    let base_url = public_site_base(&headers, &state);
    let mut listings = Vec::new();
    let mut page = 1;
    loop {
        let result = state
            .listing_repo
            .search(&ListingFilter {
                page,
                per_page: ListingFilter::MAX_PER_PAGE,
                status: Some("active".to_owned()),
                ..ListingFilter::default()
            })
            .await
            .map_err(|error| {
                tracing::error!("Could not generate sitemap: {error:?}");
                StatusCode::INTERNAL_SERVER_ERROR
            })?;
        let total_pages = result.total_pages();
        let is_empty = result.items.is_empty();
        listings.extend(result.items.into_iter().map(|listing| listing.slug));
        if page >= total_pages || is_empty {
            break;
        }
        page += 1;
    }

    let mut body = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\"><url><loc>{}</loc></url><url><loc>{}/properties</loc></url><url><loc>{}/about</loc></url><url><loc>{}/contact</loc></url>",
        xml_escape(&format!("{base_url}/")),
        xml_escape(&format!("{base_url}/properties")),
        xml_escape(&base_url),
        xml_escape(&base_url),
    );
    for slug in listings {
        body.push_str(&format!(
            "<url><loc>{}</loc></url>",
            xml_escape(&format!("{base_url}/listing/{slug}"))
        ));
    }
    body.push_str("</urlset>");

    let mut response = body.into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/xml; charset=utf-8"),
    );
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=300"),
    );
    Ok(response)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_valid_request_host_with_configured_scheme() {
        let mut headers = HeaderMap::new();
        headers.insert(header::HOST, HeaderValue::from_static("homes.example"));
        assert_eq!(
            public_site_base_from_parts(&headers, "https://canonical.example", false),
            "https://homes.example"
        );
    }

    #[test]
    fn trusts_forwarded_scheme_only_when_proxy_headers_are_enabled() {
        let mut headers = HeaderMap::new();
        headers.insert(header::HOST, HeaderValue::from_static("homes.example"));
        headers.insert("x-forwarded-proto", HeaderValue::from_static("http"));
        assert_eq!(
            public_site_base_from_parts(&headers, "https://canonical.example", false),
            "https://homes.example"
        );
        assert_eq!(
            public_site_base_from_parts(&headers, "https://canonical.example", true),
            "http://homes.example"
        );
    }

    #[test]
    fn falls_back_to_configured_url_for_invalid_hosts() {
        let mut headers = HeaderMap::new();
        headers.insert(header::HOST, HeaderValue::from_static("bad host"));
        assert_eq!(
            public_site_base_from_parts(&headers, "https://canonical.example", false),
            "https://canonical.example"
        );
    }

    #[test]
    fn escapes_xml_reserved_characters() {
        assert_eq!(
            xml_escape("https://example.test/a?x=1&y=\"<z>\""),
            "https://example.test/a?x=1&amp;y=&quot;&lt;z&gt;&quot;"
        );
    }
}
