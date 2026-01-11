use axum::{
    routing::{delete, get, patch, post, put},
    Router,
};
use std::sync::Arc;

use super::{analytics, known_apis, policies, transactions};
use crate::proxy::handler::AppState;

/// Build the dashboard API router
pub fn dashboard_routes() -> Router<Arc<AppState>> {
    Router::new()
        // Budget policies
        .route("/api/policies/:wallet_address", get(policies::get_policies))
        .route(
            "/api/policies/:wallet_address",
            post(policies::create_policy),
        )
        .route(
            "/api/policies/:wallet_address/:policy_id",
            patch(policies::update_policy),
        )
        .route(
            "/api/policies/:wallet_address/:policy_id",
            put(policies::update_policy),
        )
        .route(
            "/api/policies/:wallet_address/:policy_id",
            delete(policies::delete_policy),
        )
        .route(
            "/api/policies/:wallet_address/:policy_id/toggle",
            post(policies::toggle_policy),
        )
        // Transactions
        .route(
            "/api/transactions/:wallet_address",
            get(transactions::list_transactions),
        )
        .route(
            "/api/transactions/:wallet_address/:tx_id",
            get(transactions::get_transaction),
        )
        // Analytics
        .route(
            "/api/analytics/:wallet_address/spend",
            get(analytics::get_spend_summary),
        )
        .route(
            "/api/analytics/:wallet_address/history",
            get(analytics::get_spend_history),
        )
        .route(
            "/api/analytics/:wallet_address/denials",
            get(analytics::get_denial_stats),
        )
        // Known APIs registry
        .route("/api/known-apis", get(known_apis::list_known_apis))
        .route("/api/known-apis/:domain", get(known_apis::get_known_api))
        // Demo reset endpoint
        .route("/api/reset/:wallet_address", delete(transactions::reset_wallet_data))
}

/// Health check endpoint
pub async fn health_check() -> &'static str {
    "OK"
}
