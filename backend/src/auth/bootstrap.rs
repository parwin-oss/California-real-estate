use sqlx::PgPool;
use tracing::{info, warn};

use crate::auth::password::{hash_password, validate_password};

pub async fn bootstrap_admin(
    pool: &PgPool,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let email = match std::env::var("BOOTSTRAP_ADMIN_EMAIL") {
        Ok(value) => value.trim().to_lowercase(),
        Err(_) => {
            warn!("BOOTSTRAP_ADMIN_EMAIL is not configured; skipping admin bootstrap");
            return Ok(());
        }
    };

    let password = match std::env::var("BOOTSTRAP_ADMIN_PASSWORD") {
        Ok(value) => value,
        Err(_) => {
            warn!("BOOTSTRAP_ADMIN_PASSWORD is not configured; skipping admin bootstrap");
            return Ok(());
        }
    };

    if email.is_empty()
        || email.len() > 254
        || !email.contains('@')
        || email.starts_with('@')
        || email.ends_with('@')
    {
        return Err("BOOTSTRAP_ADMIN_EMAIL is invalid".into());
    }

    validate_password(&password)?;

    let mut transaction = pool.begin().await?;

    sqlx::query("SELECT pg_advisory_xact_lock(734921)")
        .execute(&mut *transaction)
        .await?;

    let admin_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM admin_users")
        .fetch_one(&mut *transaction)
        .await?;

    if admin_count > 0 {
        transaction.commit().await?;
        info!("Admin bootstrap skipped; an admin account already exists");
        return Ok(());
    }

    let password_hash =
        hash_password(&password).map_err(|error| std::io::Error::other(error.to_string()))?;

    sqlx::query(
        "
INSERT INTO admin_users (email, password_hash, is_active)
VALUES ($1, $2, TRUE)
ON CONFLICT (email) DO NOTHING
",
    )
    .bind(email)
    .bind(password_hash)
    .execute(&mut *transaction)
    .await?;

    transaction.commit().await?;

    info!("Initial admin account bootstrap completed");

    Ok(())
}
