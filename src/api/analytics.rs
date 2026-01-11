use axum::{
    extract::{Path, Query, State},
    Json,
};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::db::models::PeriodType;
use crate::error::AppResult;
use crate::proxy::handler::AppState;

/// Query parameters for spend analytics
#[derive(Debug, Deserialize)]
pub struct SpendQuery {
    #[serde(default = "default_period")]
    pub period: String,
}

fn default_period() -> String {
    "daily".to_string()
}

/// Spend summary response
#[derive(Debug, Serialize)]
pub struct SpendSummaryResponse {
    pub wallet_address: String,
    pub period: String,
    pub period_start: DateTime<Utc>,
    pub period_end: DateTime<Utc>,
    pub total_spend_usd: f64,
    pub transaction_count: u64,
    pub by_api: Vec<ApiSpendSummary>,
}

#[derive(Debug, Serialize)]
pub struct ApiSpendSummary {
    pub api_domain: String,
    pub spend_usd: f64,
    pub transaction_count: u64,
    pub percentage: f64,
}

/// Get spend summary for a wallet
pub async fn get_spend_summary(
    State(state): State<Arc<AppState>>,
    Path(wallet_address): Path<String>,
    Query(query): Query<SpendQuery>,
) -> AppResult<Json<SpendSummaryResponse>> {
    let period_type = match query.period.as_str() {
        "weekly" => PeriodType::Weekly,
        "monthly" => PeriodType::Monthly,
        _ => PeriodType::Daily,
    };

    let total_spend = state
        .aggregates_repo
        .get_total_spend(&wallet_address, period_type)
        .await?;

    let by_api_data = state
        .aggregates_repo
        .get_spend_by_api(&wallet_address, period_type)
        .await?;

    let by_api: Vec<ApiSpendSummary> = by_api_data
        .into_iter()
        .map(|(domain, spend, count)| ApiSpendSummary {
            api_domain: domain,
            spend_usd: spend,
            transaction_count: count,
            percentage: if total_spend > 0.0 {
                (spend / total_spend) * 100.0
            } else {
                0.0
            },
        })
        .collect();

    let transaction_count: u64 = by_api.iter().map(|a| a.transaction_count).sum();

    Ok(Json(SpendSummaryResponse {
        wallet_address,
        period: query.period,
        period_start: period_type.current_period_start(),
        period_end: period_type.current_period_end(),
        total_spend_usd: total_spend,
        transaction_count,
        by_api,
    }))
}

/// Historical spend data for charting
#[derive(Debug, Serialize)]
pub struct SpendHistoryResponse {
    pub wallet_address: String,
    pub period: String,
    pub data: Vec<SpendDataPoint>,
}

#[derive(Debug, Serialize)]
pub struct SpendDataPoint {
    pub period_start: DateTime<Utc>,
    pub period_end: DateTime<Utc>,
    pub total_usd: f64,
    pub transaction_count: u64,
}

/// Query params for history
#[derive(Debug, Deserialize)]
pub struct HistoryQuery {
    #[serde(default = "default_period")]
    pub period: String,
    #[serde(default = "default_num_periods")]
    pub num_periods: i32,
}

fn default_num_periods() -> i32 {
    30
}

/// Get historical spend data
pub async fn get_spend_history(
    State(state): State<Arc<AppState>>,
    Path(wallet_address): Path<String>,
    Query(query): Query<HistoryQuery>,
) -> AppResult<Json<SpendHistoryResponse>> {
    let period_type = match query.period.as_str() {
        "weekly" => PeriodType::Weekly,
        "monthly" => PeriodType::Monthly,
        _ => PeriodType::Daily,
    };

    let data = state
        .aggregates_repo
        .get_historical_spend(&wallet_address, period_type, query.num_periods)
        .await?;

    let data_points: Vec<SpendDataPoint> = data
        .into_iter()
        .map(|d| SpendDataPoint {
            period_start: d.period_start,
            period_end: d.period_end,
            total_usd: d.total_usd,
            transaction_count: d.transaction_count,
        })
        .collect();

    Ok(Json(SpendHistoryResponse {
        wallet_address,
        period: query.period,
        data: data_points,
    }))
}

/// Denial statistics response
#[derive(Debug, Serialize)]
pub struct DenialStatsResponse {
    pub wallet_address: String,
    pub total_denials: u64,
    pub recent_denials: Vec<DenialSummary>,
    pub by_reason: Vec<DenialReasonCount>,
}

#[derive(Debug, Serialize)]
pub struct DenialSummary {
    pub api_domain: String,
    pub endpoint: String,
    pub reason: String,
    pub requested_amount_usd: f64,
    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct DenialReasonCount {
    pub reason: String,
    pub count: u64,
}

/// Get denial statistics
pub async fn get_denial_stats(
    State(state): State<Arc<AppState>>,
    Path(wallet_address): Path<String>,
) -> AppResult<Json<DenialStatsResponse>> {
    let recent = state.denials_repo.list_by_wallet(&wallet_address, 20).await?;

    let by_reason = state
        .denials_repo
        .get_denial_stats(&wallet_address)
        .await?
        .into_iter()
        .map(|(reason, count)| DenialReasonCount {
            reason: reason.to_string(),
            count,
        })
        .collect();

    let total_denials: u64 = state
        .denials_repo
        .count_recent(&wallet_address, chrono::Utc::now() - chrono::Duration::days(30))
        .await?;

    let recent_denials: Vec<DenialSummary> = recent
        .into_iter()
        .map(|d| DenialSummary {
            api_domain: d.api_domain,
            endpoint: d.endpoint,
            reason: d.denial_reason.to_string(),
            requested_amount_usd: d.requested_amount_usd,
            timestamp: d.timestamp,
        })
        .collect();

    Ok(Json(DenialStatsResponse {
        wallet_address,
        total_denials,
        recent_denials,
        by_reason,
    }))
}
