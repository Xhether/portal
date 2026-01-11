use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    // Database errors
    #[error("Database error: {0}")]
    Database(#[from] mongodb::error::Error),

    // BSON serialization errors
    #[error("BSON serialization error: {0}")]
    BsonSerialization(#[from] bson::ser::Error),

    // HTTP client errors
    #[error("HTTP request failed: {0}")]
    HttpRequest(#[from] reqwest::Error),

    // x402 parsing errors
    #[error("Missing X-PAYMENT-REQUIRED header in 402 response")]
    MissingPaymentHeader,

    #[error("Invalid X-PAYMENT-REQUIRED header format")]
    InvalidPaymentHeader,

    // URL parsing errors
    #[error("Invalid target URL in request")]
    InvalidTargetUrl,

    #[error("Missing wallet address in request path")]
    MissingWalletAddress,

    // Payment errors
    #[error("Payment execution failed: {0}")]
    PaymentFailed(String),

    #[error("Insufficient balance for payment")]
    InsufficientBalance,

    // Policy errors
    #[error("Policy not found: {0}")]
    PolicyNotFound(String),

    // Serialization errors
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    // Generic errors
    #[error("Internal server error: {0}")]
    Internal(String),

    #[error("Bad request: {0}")]
    BadRequest(String),

    #[error("Not found: {0}")]
    NotFound(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_type, message) = match &self {
            AppError::Database(e) => {
                tracing::error!("Database error: {:?}", e);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "database_error",
                    "An internal database error occurred".to_string(),
                )
            }
            AppError::BsonSerialization(e) => {
                tracing::error!("BSON serialization error: {:?}", e);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "serialization_error",
                    "Failed to serialize data".to_string(),
                )
            }
            AppError::HttpRequest(e) => {
                tracing::error!("HTTP request error: {:?}", e);
                (
                    StatusCode::BAD_GATEWAY,
                    "upstream_error",
                    format!("Failed to reach upstream API: {}", e),
                )
            }
            AppError::MissingPaymentHeader => (
                StatusCode::BAD_GATEWAY,
                "invalid_402_response",
                self.to_string(),
            ),
            AppError::InvalidPaymentHeader => (
                StatusCode::BAD_GATEWAY,
                "invalid_402_response",
                self.to_string(),
            ),
            AppError::InvalidTargetUrl => (
                StatusCode::BAD_REQUEST,
                "invalid_url",
                self.to_string(),
            ),
            AppError::MissingWalletAddress => (
                StatusCode::BAD_REQUEST,
                "missing_wallet",
                self.to_string(),
            ),
            AppError::PaymentFailed(msg) => (
                StatusCode::PAYMENT_REQUIRED,
                "payment_failed",
                msg.clone(),
            ),
            AppError::InsufficientBalance => (
                StatusCode::PAYMENT_REQUIRED,
                "insufficient_balance",
                self.to_string(),
            ),
            AppError::PolicyNotFound(id) => (
                StatusCode::NOT_FOUND,
                "policy_not_found",
                format!("Policy {} not found", id),
            ),
            AppError::Serialization(e) => {
                tracing::error!("Serialization error: {:?}", e);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "serialization_error",
                    "Failed to process data".to_string(),
                )
            }
            AppError::Internal(msg) => {
                tracing::error!("Internal error: {}", msg);
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal_error",
                    "An internal error occurred".to_string(),
                )
            }
            AppError::BadRequest(msg) => (
                StatusCode::BAD_REQUEST,
                "bad_request",
                msg.clone(),
            ),
            AppError::NotFound(msg) => (
                StatusCode::NOT_FOUND,
                "not_found",
                msg.clone(),
            ),
        };

        let body = Json(json!({
            "error": error_type,
            "message": message,
        }));

        (status, body).into_response()
    }
}

// Result type alias for convenience
pub type AppResult<T> = Result<T, AppError>;
