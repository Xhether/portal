use chrono::{DateTime, Utc};
use futures::TryStreamExt;
use mongodb::bson::doc;

use crate::db::{DbClient, DenialDoc, DenialReason};
use crate::error::AppResult;

/// Convert chrono DateTime to bson DateTime
fn to_bson_datetime(dt: DateTime<Utc>) -> bson::DateTime {
    bson::DateTime::from_chrono(dt)
}

/// Repository for denial log operations
pub struct DenialsRepo {
    pub db: DbClient,
}

impl DenialsRepo {
    pub fn new(db: DbClient) -> Self {
        Self { db }
    }

    /// Log a denied transaction
    #[allow(clippy::too_many_arguments)]
    pub async fn log_denial(
        &self,
        wallet_address: &str,
        api_domain: &str,
        endpoint: &str,
        requested_amount_usd: f64,
        denial_reason: DenialReason,
        policy_id: &str,
        limit_type: &str,
        limit_amount: f64,
        current_spend: f64,
    ) -> AppResult<()> {
        let collection = self.db.collection::<DenialDoc>("denials");

        let denial = DenialDoc {
            id: None,
            wallet_address: wallet_address.to_string(),
            api_domain: api_domain.to_string(),
            endpoint: endpoint.to_string(),
            requested_amount_usd,
            denial_reason,
            policy_id: policy_id.to_string(),
            limit_type: limit_type.to_string(),
            limit_amount,
            current_spend,
            timestamp: Utc::now(),
        };

        collection.insert_one(&denial).await?;
        Ok(())
    }

    /// Get recent denials for a wallet
    pub async fn list_by_wallet(
        &self,
        wallet_address: &str,
        limit: i64,
    ) -> AppResult<Vec<DenialDoc>> {
        let collection = self.db.collection::<DenialDoc>("denials");

        let cursor = collection
            .find(doc! { "wallet_address": wallet_address })
            .sort(doc! { "timestamp": -1 })
            .limit(limit)
            .await?;

        let denials: Vec<DenialDoc> = cursor.try_collect().await?;
        Ok(denials)
    }

    /// Count denials for a wallet in a time period
    pub async fn count_recent(
        &self,
        wallet_address: &str,
        since: DateTime<Utc>,
    ) -> AppResult<u64> {
        let collection = self.db.collection::<DenialDoc>("denials");

        let count = collection
            .count_documents(doc! {
                "wallet_address": wallet_address,
                "timestamp": { "$gte": to_bson_datetime(since) }
            })
            .await?;

        Ok(count)
    }

    /// Get denial statistics by reason
    pub async fn get_denial_stats(
        &self,
        wallet_address: &str,
    ) -> AppResult<Vec<(DenialReason, u64)>> {
        let collection = self.db.collection::<mongodb::bson::Document>("denials");

        let pipeline = vec![
            doc! { "$match": { "wallet_address": wallet_address } },
            doc! { "$group": { "_id": "$denial_reason", "count": { "$sum": 1 } } },
            doc! { "$sort": { "count": -1 } },
        ];

        let mut cursor = collection.aggregate(pipeline).await?;
        let mut results = Vec::new();

        while let Some(doc) = cursor.try_next().await? {
            if let (Some(reason_str), Some(count)) = (
                doc.get_str("_id").ok(),
                doc.get_i64("count").ok().or_else(|| doc.get_i32("count").ok().map(|c| c as i64)),
            ) {
                let reason = match reason_str {
                    "daily_limit_exceeded" => DenialReason::DailyLimitExceeded,
                    "weekly_limit_exceeded" => DenialReason::WeeklyLimitExceeded,
                    "monthly_limit_exceeded" => DenialReason::MonthlyLimitExceeded,
                    "per_request_exceeded" => DenialReason::PerRequestExceeded,
                    "insufficient_balance" => DenialReason::InsufficientBalance,
                    _ => continue,
                };
                results.push((reason, count as u64));
            }
        }

        Ok(results)
    }
}
