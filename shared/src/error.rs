use thiserror::Error;

pub type DomainResult<T> = Result<T, DomainError>;

#[derive(Debug, Error)]
pub enum DomainError {
    #[error("The requested resource was not found.")]
    NotFound,

    #[error("Validation failed: {0}")]
    Validation(String),

    #[error("The requested resource already exists.")]
    Conflict,

    #[error("A storage operation failed: {0}")]
    Storage(String),

    #[error("You do not have permission to perform this operation.")]
    Forbidden,

    #[error("Authentication is required.")]
    Unauthorized,

    #[error("Too many requests. Please try again later.")]
    RateLimited,
}

impl DomainError {
    pub fn is_not_found(&self) -> bool {
        matches!(self, Self::NotFound)
    }

    pub fn is_validation(&self) -> bool {
        matches!(self, Self::Validation(_))
    }

    pub fn is_storage(&self) -> bool {
        matches!(self, Self::Storage(_))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_validation_error() {
        let error = DomainError::Validation("Invalid email".into());

        assert_eq!(error.to_string(), "Validation failed: Invalid email");

        assert!(error.is_validation());
    }

    #[test]
    fn identifies_not_found_error() {
        let error = DomainError::NotFound;

        assert!(error.is_not_found());
    }

    #[test]
    fn identifies_storage_error() {
        let error = DomainError::Storage("Database unavailable".into());

        assert!(error.is_storage());
    }
}
