use std::net::SocketAddr;
use std::sync::Arc;

use axum::{
    routing::{any, get},
    Router,
};
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod api;
mod budget;
mod config;
mod db;
mod error;
mod middleware;
mod payment;
mod proxy;

use api::{dashboard_routes, health_check};
use budget::{AlertService, BudgetChecker};
use config::Settings;
use db::aggregates_repo::AggregatesRepo;
use db::denials_repo::DenialsRepo;
use db::known_apis_repo::KnownApisRepo;
use db::policies_repo::PoliciesRepo;
use db::transactions_repo::TransactionsRepo;
use db::DbClient;
use payment::{CdpClient, PaymentExecutor};
use proxy::handler::AppState;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load .env file if present
    dotenvy::dotenv().ok();

    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "x402_gateway=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Starting x402 Budget Gateway");

    // Load configuration
    let settings = Settings::new().unwrap_or_else(|e| {
        tracing::warn!("Failed to load config, using defaults: {}", e);
        Settings::default()
    });

    tracing::info!(
        host = %settings.server.host,
        port = %settings.server.port,
        "Server configuration loaded"
    );

    // Initialize database connection
    let db_client = DbClient::new(&settings.mongodb).await?;
    
    // Create indexes
    db_client.create_indexes().await?;

    // Initialize CDP client for payments
    let cdp_client = CdpClient::new(&settings.cdp);
    if !cdp_client.is_configured() {
        tracing::warn!("CDP credentials not configured. Payment execution will use mock mode.");
    }

    // Initialize payment executor
    let payment_executor = PaymentExecutor::new(cdp_client);

    // Initialize repositories
    let policies_repo = PoliciesRepo::new(db_client.clone());
    let aggregates_repo = AggregatesRepo::new(db_client.clone());
    let transactions_repo = TransactionsRepo::new(db_client.clone());
    let denials_repo = DenialsRepo::new(db_client.clone());
    let known_apis_repo = KnownApisRepo::new(db_client.clone());

    // Initialize budget checker
    let budget_checker = BudgetChecker::new(
        PoliciesRepo::new(db_client.clone()),
        AggregatesRepo::new(db_client.clone()),
        TransactionsRepo::new(db_client.clone()),
        settings.budget.clone(),
    );

    // Initialize alert service
    let alert_service = AlertService::new();

    // Create shared application state
    let app_state = Arc::new(AppState {
        http_client: reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .build()?,
        db: db_client,
        budget_checker,
        payment_executor,
        alert_service,
        transactions_repo,
        policies_repo,
        aggregates_repo,
        denials_repo,
        known_apis_repo,
    });

    // Build CORS layer
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // Build the application router
    let app = Router::new()
        // Health check endpoint
        .route("/health", get(health_check))
        // Dashboard API routes
        .merge(dashboard_routes())
        // Proxy endpoint - catch all requests to /v1/*
        // The handler will parse wallet_address and target from the path
        .route("/v1/*path", any(proxy::handle_proxy_request))
        // Add shared state
        .with_state(app_state)
        // Add middleware
        .layer(TraceLayer::new_for_http())
        .layer(cors);

    // Parse server address
    let addr: SocketAddr = settings.server_addr().parse()?;

    tracing::info!("Listening on http://{}", addr);

    // Start the server
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
