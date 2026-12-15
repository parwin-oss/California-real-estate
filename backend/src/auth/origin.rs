use axum::http::{header::HOST, HeaderMap, Uri};

fn normalized_authority(authority: &str, scheme: &str) -> Option<(String, u16)> {
    let uri = format!("{scheme}://{authority}").parse::<Uri>().ok()?;
    let authority = uri.authority()?;
    let port = authority.port_u16().or(match scheme {
        "http" => Some(80),
        "https" => Some(443),
        _ => None,
    })?;
    Some((authority.host().to_ascii_lowercase(), port))
}

pub fn is_allowed_origin(
    headers: &HeaderMap,
    allowed_origins: &[String],
    trust_proxy_headers: bool,
) -> bool {
    let Some(origin) = headers.get("origin").and_then(|value| value.to_str().ok()) else {
        return false;
    };

    if allowed_origins.iter().any(|allowed| allowed == origin) {
        return true;
    }

    let Ok(origin_uri) = origin.parse::<Uri>() else {
        return false;
    };
    if !matches!(origin_uri.scheme_str(), Some("http" | "https")) {
        return false;
    }

    let Some(scheme) = origin_uri.scheme_str() else {
        return false;
    };
    let Some(origin_authority) = origin_uri.authority() else {
        return false;
    };

    let request_host = if trust_proxy_headers {
        headers
            .get("x-forwarded-host")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.split(',').next())
            .map(str::trim)
            .or_else(|| headers.get(HOST).and_then(|value| value.to_str().ok()))
    } else {
        headers.get(HOST).and_then(|value| value.to_str().ok())
    };
    let Some(request_host) = request_host else {
        return false;
    };

    normalized_authority(origin_authority.as_str(), scheme)
        == normalized_authority(request_host, scheme)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    #[test]
    fn allows_configured_origins() {
        let mut headers = HeaderMap::new();
        headers.insert("origin", HeaderValue::from_static("https://site.example"));
        assert!(is_allowed_origin(
            &headers,
            &["https://site.example".to_owned()],
            false
        ));
    }

    #[test]
    fn allows_same_host_origin_when_proxy_origin_is_not_configured() {
        let mut headers = HeaderMap::new();
        headers.insert(
            "origin",
            HeaderValue::from_static("https://unique.trycloudflare.com"),
        );
        headers.insert(HOST, HeaderValue::from_static("unique.trycloudflare.com"));
        assert!(is_allowed_origin(&headers, &[], false));
    }

    #[test]
    fn rejects_different_host_origin() {
        let mut headers = HeaderMap::new();
        headers.insert(
            "origin",
            HeaderValue::from_static("https://attacker.example"),
        );
        headers.insert(HOST, HeaderValue::from_static("unique.trycloudflare.com"));
        assert!(!is_allowed_origin(&headers, &[], false));
    }

    #[test]
    fn normalizes_default_ports_and_proxy_host_when_trusted() {
        let mut headers = HeaderMap::new();
        headers.insert("origin", HeaderValue::from_static("https://homes.example"));
        headers.insert(HOST, HeaderValue::from_static("backend.internal:3000"));
        headers.insert(
            "x-forwarded-host",
            HeaderValue::from_static("homes.example:443"),
        );
        assert!(is_allowed_origin(&headers, &[], true));
        assert!(!is_allowed_origin(&headers, &[], false));
    }
}
