use axum::{
    extract::{ConnectInfo, State},
    http::{
        header::{COOKIE, SET_COOKIE},
        HeaderMap, HeaderValue, StatusCode,
    },
    Json,
};
use serde::{Deserialize, Serialize};
use sqlx::Row;
use std::{net::SocketAddr, time::Duration};

use crate::{
    auth::{
        origin::is_allowed_origin,
        password::verify_password,
        session::{
            create_session, revoke_session, validate_session, AdminIdentity, SESSION_COOKIE_NAME,
        },
    },
    errors::ApiError,
    state::AppState,
};

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub authenticated: bool,
    pub email: Option<String>,
}

fn cookie_value(headers: &HeaderMap) -> Option<String> {
    let cookies = headers.get(COOKIE)?.to_str().ok()?;

    cookies.split(';').find_map(|cookie| {
        let (name, value) = cookie.trim().split_once('=')?;

        if name == SESSION_COOKIE_NAME {
            Some(value.to_owned())
        } else {
            None
        }
    })
}

fn check_origin(state: &AppState, headers: &HeaderMap) -> Result<(), ApiError> {
    if !is_allowed_origin(headers, &state.allowed_origins, state.trust_proxy_headers) {
        return Err(StatusCode::FORBIDDEN.into());
    }

    Ok(())
}

fn session_cookie(token: &str, secure: bool) -> Result<HeaderValue, ApiError> {
    let mut value =
        format!("{SESSION_COOKIE_NAME}={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age=43200");

    if secure {
        value.push_str("; Secure");
    }

    HeaderValue::from_str(&value).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR.into())
}

fn expired_cookie(secure: bool) -> Result<HeaderValue, ApiError> {
    let mut value = format!("{SESSION_COOKIE_NAME}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0");

    if secure {
        value.push_str("; Secure");
    }

    HeaderValue::from_str(&value).map_err(|_| StatusCode::INTERNAL_SERVER_ERROR.into())
}

pub async fn login(
    State(state): State<AppState>,
    ConnectInfo(remote): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    Json(request): Json<LoginRequest>,
) -> Result<(HeaderMap, Json<AuthResponse>), ApiError> {
    check_origin(&state, &headers)?;

    let ip = client_ip(&headers, remote.ip(), state.trust_proxy_headers);
    frontend::server_fns::check_rate_limit("login", ip, 10, Duration::from_secs(900)).map_err(
        |error| match error {
            frontend::server_fns::RateLimitError::Exceeded => {
                ApiError::from(shared::error::DomainError::RateLimited)
            }
            frontend::server_fns::RateLimitError::Unavailable => ApiError::from(
                shared::error::DomainError::Storage("Rate limiter is unavailable".to_owned()),
            ),
        },
    )?;

    let email = request.email.trim().to_lowercase();

    if email.is_empty()
        || email.len() > 254
        || request.password.is_empty()
        || request.password.len() > 128
    {
        return Err(StatusCode::UNAUTHORIZED.into());
    }

    let mut login_emails = vec![email.clone()];
    if email.eq_ignore_ascii_case(frontend::brand::EMAIL) {
        if let Ok(bootstrap_email) = std::env::var("BOOTSTRAP_ADMIN_EMAIL") {
            let bootstrap_email = bootstrap_email.trim().to_ascii_lowercase();
            if !bootstrap_email.is_empty() && !login_emails.contains(&bootstrap_email) {
                login_emails.push(bootstrap_email);
            }
        }
    }

    let row = sqlx::query(
        "
SELECT id, email, password_hash, COALESCE(locked_until > NOW(), FALSE) AS is_locked
FROM admin_users
WHERE email = ANY($1) AND is_active = TRUE
ORDER BY (email = $2) DESC
LIMIT 1
",
    )
    .bind(&login_emails)
    .bind(&email)
    .fetch_optional(&state.db)
    .await
    .map_err(|error| {
        tracing::error!("Admin login database error: {error}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    let Some(row) = row else {
        return Err(StatusCode::UNAUTHORIZED.into());
    };

    let is_locked: bool = row
        .try_get("is_locked")
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    if is_locked {
        return Err(StatusCode::UNAUTHORIZED.into());
    }

    let admin_id: i64 = row
        .try_get("id")
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let admin_email: String = row
        .try_get("email")
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let password_hash: String = row
        .try_get("password_hash")
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let valid = verify_password(&request.password, &password_hash).map_err(|error| {
        tracing::error!("Password verification failed: {error}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;

    if !valid {
        sqlx::query(
            r#"
UPDATE admin_users
SET failed_attempts = CASE
        WHEN locked_until IS NOT NULL AND locked_until <= NOW() THEN 1
        ELSE failed_attempts + 1
    END,
    locked_until = CASE
        WHEN locked_until IS NOT NULL AND locked_until <= NOW() THEN NULL
        WHEN failed_attempts + 1 >= 5 THEN NOW() + INTERVAL '15 minutes'
        ELSE locked_until
    END
WHERE id = $1
"#,
        )
        .bind(admin_id)
        .execute(&state.db)
        .await
        .map_err(|error| {
            tracing::error!("Could not record failed admin login: {error}");
            shared::error::DomainError::Storage("Could not complete login".to_owned())
        })?;
        sqlx::query(
            "INSERT INTO admin_audit_log (admin_id, action, ip) VALUES ($1, 'login_failed', $2)",
        )
        .bind(admin_id)
        .bind(remote.ip().to_string())
        .execute(&state.db)
        .await
        .map_err(|error| {
            tracing::error!("Could not record admin login audit event: {error}");
            shared::error::DomainError::Storage("Could not complete login".to_owned())
        })?;
        return Err(StatusCode::UNAUTHORIZED.into());
    }

    sqlx::query(
        "UPDATE admin_users SET failed_attempts = 0, locked_until = NULL, last_login_at = NOW() WHERE id = $1",
    )
    .bind(admin_id)
    .execute(&state.db)
    .await
    .map_err(|error| {
        tracing::error!("Could not reset admin login state: {error}");
        shared::error::DomainError::Storage("Could not complete login".to_owned())
    })?;
    sqlx::query(
        "INSERT INTO admin_audit_log (admin_id, action, ip) VALUES ($1, 'login_succeeded', $2)",
    )
    .bind(admin_id)
    .bind(remote.ip().to_string())
    .execute(&state.db)
    .await
    .map_err(|error| {
        tracing::error!("Could not record admin login audit event: {error}");
        shared::error::DomainError::Storage("Could not complete login".to_owned())
    })?;

    let user_agent = headers
        .get("user-agent")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .chars()
        .filter(|character| !character.is_control())
        .take(512)
        .collect::<String>();
    let session =
        create_session(&state.db, admin_id, &remote.ip().to_string(), &user_agent).await?;

    let mut response_headers = HeaderMap::new();

    response_headers.insert(
        SET_COOKIE,
        session_cookie(&session.token, state.cookie_secure)?,
    );

    Ok((
        response_headers,
        Json(AuthResponse {
            authenticated: true,
            email: Some(admin_email),
        }),
    ))
}

fn client_ip(
    headers: &HeaderMap,
    remote_ip: std::net::IpAddr,
    trust_proxy_headers: bool,
) -> std::net::IpAddr {
    if trust_proxy_headers {
        headers
            .get("x-real-ip")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.parse().ok())
            .unwrap_or(remote_ip)
    } else {
        remote_ip
    }
}

pub async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<(HeaderMap, StatusCode), ApiError> {
    check_origin(&state, &headers)?;

    if let Some(token) = cookie_value(&headers) {
        revoke_session(&state.db, &token).await?;
    }

    let mut response_headers = HeaderMap::new();

    response_headers.insert(SET_COOKIE, expired_cookie(state.cookie_secure)?);

    Ok((response_headers, StatusCode::NO_CONTENT))
}

pub async fn current_session(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<AuthResponse>, ApiError> {
    let Some(token) = cookie_value(&headers) else {
        return Ok(Json(AuthResponse {
            authenticated: false,
            email: None,
        }));
    };

    let admin: Option<AdminIdentity> = validate_session(&state.db, &token).await?;

    Ok(Json(AuthResponse {
        authenticated: admin.is_some(),
        email: admin.map(|identity| identity.email),
    }))
}
