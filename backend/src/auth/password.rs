use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};

use shared::error::DomainError;

use crate::errors::ApiError;

pub fn validate_password(password: &str) -> Result<(), DomainError> {
    if password.len() < 12 {
        return Err(DomainError::Validation(
            "Password must contain at least 12 characters".into(),
        ));
    }

    if password.len() > 128 {
        return Err(DomainError::Validation(
            "Password must not exceed 128 bytes".into(),
        ));
    }

    if password.trim().is_empty() {
        return Err(DomainError::Validation("Password cannot be empty".into()));
    }

    const COMMON_PASSWORDS: [&str; 12] = [
        "password1234",
        "password12345",
        "password123456",
        "letmein12345",
        "qwerty123456",
        "welcome12345",
        "admin1234567",
        "iloveyou1234",
        "changeme12345",
        "correcthorsebatterystaple",
        "123456789012",
        "abcdef123456",
    ];
    if COMMON_PASSWORDS
        .iter()
        .any(|common| password.eq_ignore_ascii_case(common))
    {
        return Err(DomainError::Validation(
            "Choose a less common password".into(),
        ));
    }

    Ok(())
}

pub fn hash_password(password: &str) -> Result<String, ApiError> {
    validate_password(password)?;

    let salt = SaltString::generate(&mut OsRng);

    let password_hash = Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map_err(|error| {
            tracing::error!("Password hashing failed: {error}");
            ApiError::from(DomainError::Storage("Password hashing failed".into()))
        })?;

    Ok(password_hash.to_string())
}

pub fn verify_password(password: &str, stored_hash: &str) -> Result<bool, ApiError> {
    if password.is_empty() || password.len() > 128 {
        return Ok(false);
    }

    let parsed_hash = PasswordHash::new(stored_hash).map_err(|error| {
        tracing::error!("Stored password hash is invalid: {error}");
        ApiError::from(DomainError::Storage(
            "Stored password hash is invalid".into(),
        ))
    })?;

    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hashes_and_verifies_password() {
        let password = "StrongPassword123!";

        let hash = hash_password(password).unwrap();

        assert_ne!(hash, password);
        assert!(verify_password(password, &hash).unwrap());
        assert!(!verify_password("WrongPassword123!", &hash).unwrap());
    }

    #[test]
    fn rejects_short_passwords() {
        assert!(validate_password("short").is_err());
    }

    #[test]
    fn rejects_long_passwords() {
        let password = "a".repeat(129);
        assert!(validate_password(&password).is_err());
    }

    #[test]
    fn rejects_common_passwords() {
        assert!(validate_password("Password1234").is_err());
        assert!(validate_password("A unique phrase 123").is_ok());
    }
}
