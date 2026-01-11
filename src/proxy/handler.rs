use axum::{
    body::Body,
    extract::{Request, State},
    http::{header, Method, StatusCode},
    response::Response,
};
use std::sync::Arc;
use std::time::Instant;

use crate::budget::{AlertService, BudgetChecker, BudgetResult};
use crate::db::aggregates_repo::AggregatesRepo;
use crate::db::denials_repo::DenialsRepo;
use crate::db::known_apis_repo::KnownApisRepo;
use crate::db::models::DenialReason;
use crate::db::policies_repo::PoliciesRepo;
use crate::db::transactions_repo::TransactionsRepo;
use crate::db::DbClient;
use crate::error::{AppError, AppResult};
use crate::payment::PaymentExecutor;
use crate::proxy::url_parser::parse_proxy_url;
use crate::proxy::x402::parse_payment_required;

/// Shared application state
pub struct AppState {
    pub http_client: reqwest::Client,
    pub db: DbClient,
    pub budget_checker: BudgetChecker,
    pub payment_executor: PaymentExecutor,
    pub alert_service: AlertService,
    pub transactions_repo: TransactionsRepo,
    pub policies_repo: PoliciesRepo,
    pub aggregates_repo: AggregatesRepo,
    pub denials_repo: DenialsRepo,
    pub known_apis_repo: KnownApisRepo,
}

/// Main proxy endpoint handler
/// 
/// URL format: /v1/{wallet_address}/{target_domain}/{path}
/// Example: GET /v1/0xABC.../api.zyte.com/scrape?url=example.com
pub async fn handle_proxy_request(
    State(state): State<Arc<AppState>>,
    request: Request,
) -> Result<Response, AppError> {
    let start = Instant::now();

    // Extract request details
    let method = request.method().clone();
    let uri = request.uri().clone();
    let path = uri.path();
    let query = uri.query();

    tracing::debug!(
        method = %method,
        path = %path,
        query = ?query,
        "Received proxy request"
    );

    // Parse the URL to extract wallet, domain, and target path
    let parsed = parse_proxy_url(path, query)?;

    tracing::info!(
        wallet = %parsed.wallet_address,
        domain = %parsed.domain,
        target = %parsed.target_url,
        "Proxying request"
    );

    // Extract headers and body from the incoming request
    let (parts, body) = request.into_parts();
    
    // Convert axum body to bytes for forwarding
    let body_bytes = axum::body::to_bytes(body, 10 * 1024 * 1024) // 10MB limit
        .await
        .map_err(|e| AppError::Internal(format!("Failed to read request body: {}", e)))?;

    // Build the forwarded request
    let mut forward_req = state
        .http_client
        .request(reqwest_method(&method), &parsed.target_url);

    // Forward relevant headers
    for (name, value) in parts.headers.iter() {
        // Skip hop-by-hop headers and host
        if !is_hop_by_hop_header(name.as_str()) && name != header::HOST {
            if let Ok(v) = value.to_str() {
                forward_req = forward_req.header(name.as_str(), v);
            }
        }
    }

    // Add body if present
    if !body_bytes.is_empty() {
        forward_req = forward_req.body(body_bytes.clone());
    }

    // Send the initial request to the target API
    let response = forward_req.send().await?;
    let response_status = response.status();

    // If not 402, just return the response as-is
    if response_status != reqwest::StatusCode::PAYMENT_REQUIRED {
        tracing::debug!(
            status = %response_status,
            "Non-402 response, forwarding directly"
        );
        return convert_response(response).await;
    }

    tracing::info!(
        domain = %parsed.domain,
        "Received 402 Payment Required, processing payment"
    );

    // Parse payment requirements from 402 response
    let payment_req = parse_payment_required(response.headers())?;

    tracing::debug!(
        amount_usd = %payment_req.amount_usd,
        recipient = %payment_req.recipient,
        network = %payment_req.network,
        "Payment requirements parsed"
    );

    // Check budget policies
    let budget_result = state
        .budget_checker
        .check(
            &parsed.wallet_address,
            &parsed.domain,
            Some(&parsed.path),
            payment_req.amount_usd,
        )
        .await?;

    match budget_result {
        BudgetResult::Denied {
            reason,
            policy_id,
            limit_type,
            limit_amount,
            current_spend,
        } => {
            tracing::warn!(
                wallet = %parsed.wallet_address,
                domain = %parsed.domain,
                reason = %reason,
                "Payment denied due to budget limit"
            );

            // Log denial
            state
                .denials_repo
                .log_denial(
                    &parsed.wallet_address,
                    &parsed.domain,
                    &parsed.path,
                    payment_req.amount_usd,
                    reason.clone(),
                    &policy_id,
                    &limit_type,
                    limit_amount,
                    current_spend,
                )
                .await?;

            // Send alert
            state
                .alert_service
                .send_denial_alert(
                    &parsed.wallet_address,
                    &parsed.domain,
                    &reason,
                    limit_amount,
                    current_spend,
                )
                .await?;

            // Return budget exceeded error
            return Ok(build_budget_exceeded_response(
                &parsed.domain,
                &reason,
                limit_amount,
                current_spend,
                payment_req.amount_usd,
            ));
        }
        BudgetResult::AllowedWithWarning { message } => {
            // Send warning notification
            state
                .alert_service
                .send_warning(&parsed.wallet_address, &message)
                .await?;
        }
        BudgetResult::Allowed => {}
    }

    // Execute payment via CDP
    let payment_proof = state
        .payment_executor
        .execute(&parsed.wallet_address, &payment_req)
        .await?;

    // Build retry request with payment proof
    let mut retry_req = state
        .http_client
        .request(reqwest_method(&method), &parsed.target_url);

    // Forward original headers
    for (name, value) in parts.headers.iter() {
        if !is_hop_by_hop_header(name.as_str()) && name != header::HOST {
            if let Ok(v) = value.to_str() {
                retry_req = retry_req.header(name.as_str(), v);
            }
        }
    }

    // Add payment proof header
    retry_req = retry_req.header("X-PAYMENT", &payment_proof.proof_header);

    // Add body if present
    if !body_bytes.is_empty() {
        retry_req = retry_req.body(body_bytes);
    }

    // Send retry request
    let final_response = retry_req.send().await?;
    let final_status = final_response.status();
    let latency_ms = start.elapsed().as_millis() as u64;

    tracing::info!(
        status = %final_status,
        latency_ms = %latency_ms,
        "Payment completed, got final response"
    );

    // Log successful transaction (don't fail the request if logging fails)
    if let Err(e) = state
        .transactions_repo
        .log_transaction(
            &parsed.wallet_address,
            &parsed.domain,
            &parsed.path,
            method.as_str(),
            payment_req.amount_usd,
            &payment_req.amount_raw,
            &payment_req.currency,
            &payment_req.recipient,
            &payment_req.network,
            &payment_proof.tx_hash,
            &payment_proof.proof_header,
            latency_ms,
            None,
        )
        .await
    {
        tracing::warn!(error = %e, "Failed to log transaction");
    }

    // Update spend aggregates (don't fail the request if update fails)
    if let Err(e) = state
        .aggregates_repo
        .increment_spend(
            &parsed.wallet_address,
            &parsed.domain,
            payment_req.amount_usd,
            Some(&parsed.path),
        )
        .await
    {
        tracing::warn!(error = %e, "Failed to update spend aggregates");
    }

    // Update known API last seen
    state.known_apis_repo.touch(&parsed.domain).await.ok();

    // Convert and return response
    convert_response(final_response).await
}

/// Convert reqwest response to axum response
async fn convert_response(response: reqwest::Response) -> AppResult<Response> {
    let status = StatusCode::from_u16(response.status().as_u16())
        .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);

    let mut builder = Response::builder().status(status);

    // Copy headers
    for (name, value) in response.headers().iter() {
        if !is_hop_by_hop_header(name.as_str()) {
            if let Ok(v) = value.to_str() {
                builder = builder.header(name.as_str(), v);
            }
        }
    }

    // Get body
    let body = response
        .bytes()
        .await
        .map_err(|e| AppError::Internal(format!("Failed to read response body: {}", e)))?;

    builder
        .body(Body::from(body))
        .map_err(|e| AppError::Internal(format!("Failed to build response: {}", e)))
}

/// Convert axum Method to reqwest Method
fn reqwest_method(method: &Method) -> reqwest::Method {
    match *method {
        Method::GET => reqwest::Method::GET,
        Method::POST => reqwest::Method::POST,
        Method::PUT => reqwest::Method::PUT,
        Method::DELETE => reqwest::Method::DELETE,
        Method::PATCH => reqwest::Method::PATCH,
        Method::HEAD => reqwest::Method::HEAD,
        Method::OPTIONS => reqwest::Method::OPTIONS,
        _ => reqwest::Method::GET,
    }
}

/// Check if header is a hop-by-hop header that shouldn't be forwarded
fn is_hop_by_hop_header(name: &str) -> bool {
    matches!(
        name.to_lowercase().as_str(),
        "connection"
            | "keep-alive"
            | "proxy-authenticate"
            | "proxy-authorization"
            | "te"
            | "trailers"
            | "transfer-encoding"
            | "upgrade"
    )
}

/// Build a 429 response for budget exceeded
fn build_budget_exceeded_response(
    api: &str,
    reason: &DenialReason,
    limit: f64,
    current: f64,
    requested: f64,
) -> Response {
    let period_type = match reason {
        DenialReason::DailyLimitExceeded => "daily",
        DenialReason::WeeklyLimitExceeded => "weekly",
        DenialReason::MonthlyLimitExceeded => "monthly",
        DenialReason::PerRequestExceeded => "per_request",
        DenialReason::InsufficientBalance => "balance",
    };

    // Calculate when the limit resets
    let resets_at = match reason {
        DenialReason::DailyLimitExceeded => {
            Some(crate::db::models::PeriodType::Daily.current_period_end())
        }
        DenialReason::WeeklyLimitExceeded => {
            Some(crate::db::models::PeriodType::Weekly.current_period_end())
        }
        DenialReason::MonthlyLimitExceeded => {
            Some(crate::db::models::PeriodType::Monthly.current_period_end())
        }
        _ => None,
    };

    let mut body = serde_json::json!({
        "error": "budget_exceeded",
        "api": api,
        "limit_type": period_type,
        "limit_amount": limit,
        "current_spend": current,
        "requested_amount": requested,
    });

    if let Some(reset) = resets_at {
        body["resets_at"] = serde_json::json!(reset.to_rfc3339());
    }

    Response::builder()
        .status(StatusCode::TOO_MANY_REQUESTS)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap()
}
