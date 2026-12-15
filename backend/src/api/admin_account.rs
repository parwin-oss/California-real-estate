use axum::{
    extract::{Extension, State},
    http::{header::SET_COOKIE, HeaderMap, HeaderValue},
    Json,
};
use serde::{Deserialize, Serialize};
use sqlx::Row;

use crate::{
    auth::{
        password::{hash_password, validate_password, verify_password},
        session::{AdminIdentity, SESSION_COOKIE_NAME},
    },
    errors::ApiError,
    state::AppState,
};
use shared::error::DomainError;

#[derive(Debug, Serialize)]
pub struct AccountResponse {
    pub email: String,
}

#[derive(Debug, Deserialize)]
pub struct ChangeEmailRequest {
    pub new_email: String,
    pub current_password: String,
}

#[derive(Debug, Deserialize)]
pub struct ChangePasswordRequest {
    pub current_password: String,
    pub new_password: String,
    pub confirm_password: String,
}

fn normalize_email(value: &str) -> Result<String, ApiError> {
    let email = value.trim().to_ascii_lowercase();
    if email.len() > 254 {
        return Err(DomainError::Validation("Email address is too long".into()).into());
    }
    let Some((local, domain)) = email.split_once('@') else {
        return Err(DomainError::Validation("Enter a valid email address".into()).into());
    };
    if local.is_empty()
        || domain.is_empty()
        || domain.starts_with('.')
        || domain.ends_with('.')
        || !domain.contains('.')
        || email.chars().any(char::is_whitespace)
    {
        return Err(DomainError::Validation("Enter a valid email address".into()).into());
    }
    Ok(email)
}

async fn verify_current_password(
    state: &AppState,
    admin_id: i64,
    current_password: &str,
) -> Result<(), ApiError> {
    let row =
        sqlx::query("SELECT password_hash FROM admin_users WHERE id = $1 AND is_active = TRUE")
            .bind(admin_id)
            .fetch_optional(&state.db)
            .await
            .map_err(|error| {
                tracing::error!("Could not load admin account: {error}");
                ApiError::from(DomainError::Storage("Could not verify account".into()))
            })?
            .ok_or(DomainError::Unauthorized)?;

    let password_hash: String = row
        .try_get("password_hash")
        .map_err(|_| DomainError::Storage("Could not verify account".into()))?;
    if !verify_password(current_password, &password_hash)? {
        return Err(DomainError::Unauthorized.into());
    }
    Ok(())
}

pub async fn get_account(
    State(state): State<AppState>,
    Extension(admin): Extension<AdminIdentity>,
) -> Result<Json<AccountResponse>, ApiError> {
    let email: Option<String> =
        sqlx::query_scalar("SELECT email FROM admin_users WHERE id = $1 AND is_active = TRUE")
            .bind(admin.id)
            .fetch_optional(&state.db)
            .await
            .map_err(|error| {
                tracing::error!("Could not load current admin account: {error}");
                ApiError::from(DomainError::Storage("Could not load account".into()))
            })?;

    Ok(Json(AccountResponse {
        email: email.ok_or(DomainError::Unauthorized)?,
    }))
}

pub async fn change_email(
    State(state): State<AppState>,
    Extension(admin): Extension<AdminIdentity>,
    Json(input): Json<ChangeEmailRequest>,
) -> Result<Json<AccountResponse>, ApiError> {
    let new_email = normalize_email(&input.new_email)?;
    verify_current_password(&state, admin.id, &input.current_password).await?;

    let mut transaction = state.db.begin().await.map_err(|error| {
        tracing::error!("Could not start email change transaction: {error}");
        ApiError::from(DomainError::Storage("Could not change email".into()))
    })?;

    let duplicate: bool = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM admin_users WHERE email = $1 AND id <> $2)",
    )
    .bind(&new_email)
    .bind(admin.id)
    .fetch_one(&mut *transaction)
    .await
    .map_err(|error| {
        tracing::error!("Could not check admin email uniqueness: {error}");
        ApiError::from(DomainError::Storage("Could not change email".into()))
    })?;
    if duplicate {
        return Err(DomainError::Conflict.into());
    }

    let result = sqlx::query(
        "UPDATE admin_users SET email = $1, updated_at = NOW() WHERE id = $2 AND is_active = TRUE",
    )
    .bind(&new_email)
    .bind(admin.id)
    .execute(&mut *transaction)
    .await
    .map_err(|error| {
        if let sqlx::Error::Database(database_error) = &error {
            if database_error.code().as_deref() == Some("23505") {
                return ApiError::from(DomainError::Conflict);
            }
        }
        tracing::error!("Could not update admin email: {error}");
        ApiError::from(DomainError::Storage("Could not change email".into()))
    })?;

    if result.rows_affected() != 1 {
        return Err(DomainError::Unauthorized.into());
    }

    sqlx::query(
        "INSERT INTO admin_audit_log (admin_id, action, target) VALUES ($1, 'email_changed', $2)",
    )
    .bind(admin.id)
    .bind(&new_email)
    .execute(&mut *transaction)
    .await
    .map_err(|error| {
        tracing::error!("Could not record admin email change: {error}");
        ApiError::from(DomainError::Storage("Could not change email".into()))
    })?;

    transaction.commit().await.map_err(|error| {
        tracing::error!("Could not commit admin email change: {error}");
        ApiError::from(DomainError::Storage("Could not change email".into()))
    })?;

    Ok(Json(AccountResponse { email: new_email }))
}

pub async fn change_password(
    State(state): State<AppState>,
    Extension(admin): Extension<AdminIdentity>,
    Json(input): Json<ChangePasswordRequest>,
) -> Result<(HeaderMap, Json<AccountResponse>), ApiError> {
    if input.new_password != input.confirm_password {
        return Err(DomainError::Validation("New passwords do not match".into()).into());
    }
    validate_password(&input.new_password)?;
    verify_current_password(&state, admin.id, &input.current_password).await?;
    let password_hash = hash_password(&input.new_password)?;

    let mut transaction = state.db.begin().await.map_err(|error| {
        tracing::error!("Could not start password change transaction: {error}");
        ApiError::from(DomainError::Storage("Could not change password".into()))
    })?;

    let result = sqlx::query(
        "UPDATE admin_users SET password_hash = $1, failed_attempts = 0, locked_until = NULL, updated_at = NOW() WHERE id = $2 AND is_active = TRUE",
    )
    .bind(&password_hash)
    .bind(admin.id)
    .execute(&mut *transaction)
    .await
    .map_err(|error| {
        tracing::error!("Could not update admin password: {error}");
        ApiError::from(DomainError::Storage("Could not change password".into()))
    })?;
    if result.rows_affected() != 1 {
        return Err(DomainError::Unauthorized.into());
    }

    sqlx::query("DELETE FROM admin_sessions WHERE admin_id = $1")
        .bind(admin.id)
        .execute(&mut *transaction)
        .await
        .map_err(|error| {
            tracing::error!("Could not revoke admin sessions: {error}");
            ApiError::from(DomainError::Storage("Could not change password".into()))
        })?;

    sqlx::query("INSERT INTO admin_audit_log (admin_id, action) VALUES ($1, 'password_changed')")
        .bind(admin.id)
        .execute(&mut *transaction)
        .await
        .map_err(|error| {
            tracing::error!("Could not record admin password change: {error}");
            ApiError::from(DomainError::Storage("Could not change password".into()))
        })?;

    transaction.commit().await.map_err(|error| {
        tracing::error!("Could not commit admin password change: {error}");
        ApiError::from(DomainError::Storage("Could not change password".into()))
    })?;

    let mut headers = HeaderMap::new();
    let mut cookie = format!("{SESSION_COOKIE_NAME}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0");
    if state.cookie_secure {
        cookie.push_str("; Secure");
    }
    headers.insert(
        SET_COOKIE,
        HeaderValue::from_str(&cookie).unwrap_or_else(|_| HeaderValue::from_static("")),
    );

    Ok((headers, Json(AccountResponse { email: admin.email })))
}

#[cfg(test)]
mod tests {
    use super::normalize_email;

    #[test]
    fn normalizes_valid_email() {
        assert_eq!(
            normalize_email("  Najaf.Example@Example.COM  ").unwrap(),
            "najaf.example@example.com"
        );
    }

    #[test]
    fn rejects_invalid_email() {
        assert!(normalize_email("not-an-email").is_err());
        assert!(normalize_email("person@example").is_err());
    }
}
