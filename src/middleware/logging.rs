//! Request/response logging middleware

use axum::{
    body::Body,
    extract::Request,
    middleware::Next,
    response::Response,
};
use std::time::Instant;
use tower_http::trace::{DefaultMakeSpan, DefaultOnResponse, TraceLayer};
use tracing::Level;

/// Create a trace layer for request/response logging
pub fn request_logging_layer() -> TraceLayer<
    tower_http::classify::SharedClassifier<tower_http::classify::ServerErrorsAsFailures>,
> {
    TraceLayer::new_for_http()
        .make_span_with(DefaultMakeSpan::new().level(Level::INFO))
        .on_response(DefaultOnResponse::new().level(Level::INFO))
}

/// Middleware function to log request details
pub async fn log_request(request: Request, next: Next) -> Response {
    let start = Instant::now();
    let method = request.method().clone();
    let uri = request.uri().clone();
    let path = uri.path().to_string();

    // Extract wallet address if present in path
    let wallet = extract_wallet_from_path(&path);

    tracing::info!(
        method = %method,
        path = %path,
        wallet = ?wallet,
        "Incoming request"
    );

    let response = next.run(request).await;
    let latency = start.elapsed();

    tracing::info!(
        method = %method,
        path = %path,
        status = %response.status().as_u16(),
        latency_ms = %latency.as_millis(),
        "Request completed"
    );

    response
}

/// Extract wallet address from path like /v1/{wallet}/...
fn extract_wallet_from_path(path: &str) -> Option<&str> {
    let parts: Vec<&str> = path.trim_start_matches('/').split('/').collect();
    if parts.len() >= 2 && parts[0] == "v1" {
        Some(parts[1])
    } else {
        None
    }
}

/// Custom make span for tracing with additional context
pub fn make_span_with_wallet(request: &Request<Body>) -> tracing::Span {
    let path = request.uri().path();
    let wallet = extract_wallet_from_path(path);
    let method = request.method().as_str();

    tracing::info_span!(
        "request",
        method = %method,
        path = %path,
        wallet = ?wallet,
        status = tracing::field::Empty,
        latency_ms = tracing::field::Empty,
    )
}
