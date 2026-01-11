//! CORS middleware configuration

use axum::http::{HeaderValue, Method};
use tower_http::cors::{Any, CorsLayer};

/// Create a CORS layer configured for the gateway
///
/// In production, you should configure specific origins
/// rather than allowing all origins.
pub fn cors_layer() -> CorsLayer {
    CorsLayer::new()
        // Allow any origin (configure specific origins in production)
        .allow_origin(Any)
        // Allow all common HTTP methods
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
            Method::HEAD,
        ])
        // Allow any headers
        .allow_headers(Any)
        // Allow credentials
        .allow_credentials(false)
        // Cache preflight response for 1 hour
        .max_age(std::time::Duration::from_secs(3600))
}

/// Create a CORS layer with specific allowed origins
pub fn cors_layer_with_origins(origins: &[&str]) -> CorsLayer {
    let origins: Vec<HeaderValue> = origins
        .iter()
        .filter_map(|o| o.parse().ok())
        .collect();

    CorsLayer::new()
        .allow_origin(origins)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
            Method::HEAD,
        ])
        .allow_headers(Any)
        .allow_credentials(true)
        .max_age(std::time::Duration::from_secs(3600))
}
