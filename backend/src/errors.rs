use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;
use shared::error::DomainError;

#[derive(Debug)]
pub struct ApiError(pub DomainError);
impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.0)
    }
}

#[derive(Debug, Serialize)]
pub struct ErrorResponse {
    pub error: ErrorBody,
}

#[derive(Debug, Serialize)]
pub struct ErrorBody {
    pub code: &'static str,
    pub message: &'static str,
}

impl From<DomainError> for ApiError {
    fn from(error: DomainError) -> Self {
        Self(error)
    }
}

impl From<StatusCode> for ApiError {
    fn from(status: StatusCode) -> Self {
        let error = match status {
            StatusCode::TOO_MANY_REQUESTS => DomainError::RateLimited,
            StatusCode::UNAUTHORIZED => DomainError::Unauthorized,
            StatusCode::FORBIDDEN => DomainError::Forbidden,
            StatusCode::NOT_FOUND => DomainError::NotFound,
            _ => DomainError::Storage("HTTP operation failed".into()),
        };

        Self(error)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code, message) = match self.0 {
            DomainError::NotFound => (
                StatusCode::NOT_FOUND,
                "not_found",
                "The requested resource was not found",
            ),

            DomainError::Validation(_) => (
                StatusCode::BAD_REQUEST,
                "validation_error",
                "The submitted data is invalid",
            ),

            DomainError::Conflict => (
                StatusCode::CONFLICT,
                "conflict",
                "The resource already exists",
            ),

            DomainError::Forbidden => (
                StatusCode::FORBIDDEN,
                "forbidden",
                "You do not have permission to perform this action",
            ),

            DomainError::Unauthorized => (
                StatusCode::UNAUTHORIZED,
                "unauthorized",
                "Authentication is required",
            ),

            DomainError::RateLimited => (
                StatusCode::TOO_MANY_REQUESTS,
                "rate_limited",
                "Too many requests. Please try again later.",
            ),

            DomainError::Storage(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal_error",
                "An internal server error occurred",
            ),
        };

        let body = ErrorResponse {
            error: ErrorBody { code, message },
        };

        (status, Json(body)).into_response()
    }
}
