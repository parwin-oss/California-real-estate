use rand::{rngs::OsRng, RngCore};
use serde::Serialize;
use sha2::{Digest, Sha256};
use sqlx::PgPool;

use shared::error::DomainError;

pub const SESSION_COOKIE_NAME: &str = "zuno_admin_session";

const SESSION_DURATION_HOURS: i64 = 12;

#[derive(Debug, Clone, Serialize)]
pub struct AdminIdentity {
    pub id: i64,
    pub email: String,
}

#[derive(Debug)]
pub struct CreatedSession {
    pub token: String,
}

fn generate_token() -> String {
    let mut bytes = [0_u8; 32];
    OsRng.fill_bytes(&mut bytes);

    let mut token = String::with_capacity(64);

    for byte in bytes {
        use std::fmt::Write;
        let _ = write!(&mut token, "{byte:02x}");
    }

    token
}

fn hash_token(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());

    let mut hash = String::with_capacity(64);

    for byte in digest {
        use std::fmt::Write;
        let _ = write!(&mut hash, "{byte:02x}");
    }

    hash
}

pub async fn create_session(
    pool: &PgPool,
    admin_id: i64,
    ip: &str,
    user_agent: &str,
) -> Result<CreatedSession, DomainError> {
    let token = generate_token();
    let token_hash = hash_token(&token);

    let result = sqlx::query(
        "
INSERT INTO admin_sessions (
admin_id,
token_hash,
expires_at,
ip,
user_agent
)
SELECT
id,
$2,
NOW() + ($3 * INTERVAL '1 hour'),
$4,
$5
FROM admin_users
WHERE id = $1 AND is_active = TRUE
",
    )
    .bind(admin_id)
    .bind(token_hash)
    .bind(SESSION_DURATION_HOURS)
    .bind(ip)
    .bind(user_agent)
    .execute(pool)
    .await
    .map_err(|error| {
        tracing::error!("Could not create admin session: {error}");
        DomainError::Storage("Could not create session".into())
    })?;

    if result.rows_affected() != 1 {
        return Err(DomainError::Unauthorized);
    }

    Ok(CreatedSession { token })
}

pub async fn validate_session(
    pool: &PgPool,
    token: &str,
) -> Result<Option<AdminIdentity>, DomainError> {
    if token.len() != 64 || !token.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Ok(None);
    }

    let token_hash = hash_token(token);

    let admin = sqlx::query_as::<_, (i64, String)>(
        "
UPDATE admin_sessions AS sessions
SET last_activity_at = NOW()
FROM admin_users AS admins
WHERE
sessions.admin_id = admins.id
AND sessions.token_hash = $1
AND sessions.expires_at > NOW()
AND admins.is_active = TRUE
RETURNING admins.id, admins.email
",
    )
    .bind(token_hash)
    .fetch_optional(pool)
    .await
    .map_err(|error| {
        tracing::error!("Could not validate admin session: {error}");
        DomainError::Storage("Could not validate session".into())
    })?;

    Ok(admin.map(|(id, email)| AdminIdentity { id, email }))
}

pub async fn revoke_session(pool: &PgPool, token: &str) -> Result<(), DomainError> {
    if token.len() != 64 || !token.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Ok(());
    }

    let token_hash = hash_token(token);

    sqlx::query("DELETE FROM admin_sessions WHERE token_hash = $1")
        .bind(token_hash)
        .execute(pool)
        .await
        .map_err(|error| {
            tracing::error!("Could not revoke admin session: {error}");
            DomainError::Storage("Could not revoke session".into())
        })?;

    Ok(())
}
