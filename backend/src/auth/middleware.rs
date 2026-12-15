use crate::{
    auth::{
        origin::is_allowed_origin,
        session::{validate_session, SESSION_COOKIE_NAME},
    },
    state::AppState,
};
use axum::{
    extract::State,
    http::{header::COOKIE, HeaderMap, Method, Request, StatusCode},
    middleware::Next,
    response::Response,
};

fn get_session_token(headers: &HeaderMap) -> Option<String> {
    let cookie_header = headers.get(COOKIE)?.to_str().ok()?;

    cookie_header.split(';').find_map(|cookie| {
        let (name, value) = cookie.trim().split_once('=')?;

        if name == SESSION_COOKIE_NAME && !value.is_empty() {
            Some(value.to_owned())
        } else {
            None
        }
    })
}

pub async fn require_admin(
    State(state): State<AppState>,
    mut request: Request<axum::body::Body>,
    next: Next,
) -> Result<Response, StatusCode> {
    let token = get_session_token(request.headers()).ok_or(StatusCode::UNAUTHORIZED)?;

    let admin = validate_session(&state.db, &token)
        .await
        .map_err(|error| {
            tracing::error!("Admin session validation failed: {error:?}");
            StatusCode::INTERNAL_SERVER_ERROR
        })?
        .ok_or(StatusCode::UNAUTHORIZED)?;

    if !matches!(
        *request.method(),
        Method::GET | Method::HEAD | Method::OPTIONS
    ) && !is_allowed_origin(
        request.headers(),
        &state.allowed_origins,
        state.trust_proxy_headers,
    ) {
        return Err(StatusCode::FORBIDDEN);
    }

    request.extensions_mut().insert(admin);

    let mut response = next.run(request).await;
    response.headers_mut().insert(
        axum::http::header::CACHE_CONTROL,
        axum::http::HeaderValue::from_static("no-store"),
    );

    Ok(response)
}
