use axum::{
    extract::{Path, Query, State},
    Json,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::db::models::TransactionDoc;
use crate::error::AppResult;
use crate::proxy::handler::AppState;

/// Query parameters for listing transactions
#[derive(Debug, Deserialize)]
pub struct ListTransactionsQuery {
    #[serde(default = "default_limit")]
    pub limit: i64,
    #[serde(default)]
    pub offset: u64,
    pub api_domain: Option<String>,
    pub start_date: Option<DateTime<Utc>>,
    pub end_date: Option<DateTime<Utc>>,
}

fn default_limit() -> i64 {
    50
}

/// Response for transaction list
#[derive(Debug, Serialize)]
pub struct TransactionsResponse {
    pub transactions: Vec<TransactionResponse>,
    pub total: u64,
    pub limit: i64,
    pub offset: u64,
}

#[derive(Debug, Serialize)]
pub struct TransactionResponse {
    pub id: String,
    pub api_domain: String,
    pub endpoint: String,
    pub method: String,
    pub cost_usd: f64,
    pub currency: String,
    pub recipient_address: String,
    pub network: String,
    pub tx_hash: String,
    pub timestamp: DateTime<Utc>,
    pub latency_ms: u64,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_tag: Option<String>,
}

impl From<TransactionDoc> for TransactionResponse {
    fn from(t: TransactionDoc) -> Self {
        Self {
            id: t.id.map(|id| id.to_hex()).unwrap_or_default(),
            api_domain: t.api_domain,
            endpoint: t.endpoint,
            method: t.method,
            cost_usd: t.cost_usd,
            currency: t.currency,
            recipient_address: t.recipient_address,
            network: t.network,
            tx_hash: t.tx_hash,
            timestamp: t.timestamp,
            latency_ms: t.latency_ms,
            status: format!("{:?}", t.status).to_lowercase(),
            request_tag: t.request_tag,
        }
    }
}

/// List transactions for a wallet
pub async fn list_transactions(
    State(state): State<Arc<AppState>>,
    Path(wallet_address): Path<String>,
    Query(query): Query<ListTransactionsQuery>,
) -> AppResult<Json<TransactionsResponse>> {
    let transactions = if let Some(api_domain) = &query.api_domain {
        state
            .transactions_repo
            .list_by_api(&wallet_address, api_domain, query.limit)
            .await?
    } else if let (Some(start), Some(end)) = (query.start_date, query.end_date) {
        state
            .transactions_repo
            .list_by_time_range(&wallet_address, start, end, query.limit)
            .await?
    } else {
        state
            .transactions_repo
            .list_by_wallet(&wallet_address, query.limit, query.offset)
            .await?
    };

    let total = state.transactions_repo.count_by_wallet(&wallet_address).await?;

    Ok(Json(TransactionsResponse {
        transactions: transactions.into_iter().map(Into::into).collect(),
        total,
        limit: query.limit,
        offset: query.offset,
    }))
}

/// Get a single transaction by ID
pub async fn get_transaction(
    State(_state): State<Arc<AppState>>,
    Path((_wallet_address, _tx_id)): Path<(String, String)>,
) -> AppResult<Json<TransactionResponse>> {
    // TODO: Implement single transaction lookup
    Err(crate::error::AppError::NotFound("Not implemented".into()))
}

/// Reset response
#[derive(Debug, Serialize)]
pub struct ResetResponse {
    pub success: bool,
    pub deleted: DeletedCounts,
}

#[derive(Debug, Serialize)]
pub struct DeletedCounts {
    pub transactions: u64,
    pub policies: u64,
    pub aggregates: u64,
    pub denials: u64,
}

/// Reset all data for a wallet (for demo purposes)
pub async fn reset_wallet_data(
    State(state): State<Arc<AppState>>,
    Path(wallet_address): Path<String>,
) -> AppResult<Json<ResetResponse>> {
    use mongodb::bson::doc;
    
    // Delete transactions
    let tx_result = state.transactions_repo.db
        .collection::<mongodb::bson::Document>("transactions")
        .delete_many(doc! { "wallet_address": &wallet_address })
        .await?;
    
    // Delete policies
    let pol_result = state.policies_repo.db
        .collection::<mongodb::bson::Document>("policies")
        .delete_many(doc! { "wallet_address": &wallet_address })
        .await?;
    
    // Delete aggregates
    let agg_result = state.aggregates_repo.db
        .collection::<mongodb::bson::Document>("spend_aggregates")
        .delete_many(doc! { "wallet_address": &wallet_address })
        .await?;
    
    // Delete denials
    let den_result = state.denials_repo.db
        .collection::<mongodb::bson::Document>("denial_logs")
        .delete_many(doc! { "wallet_address": &wallet_address })
        .await?;
    
    tracing::info!(
        wallet = %wallet_address,
        transactions = tx_result.deleted_count,
        policies = pol_result.deleted_count,
        "Reset wallet data"
    );
    
    Ok(Json(ResetResponse {
        success: true,
        deleted: DeletedCounts {
            transactions: tx_result.deleted_count,
            policies: pol_result.deleted_count,
            aggregates: agg_result.deleted_count,
            denials: den_result.deleted_count,
        },
    }))
}
