use chrono::{DateTime, Utc};
use futures::TryStreamExt;
use mongodb::bson::doc;

use crate::db::{DbClient, TransactionDoc, TransactionStatus};
use crate::error::AppResult;

/// Convert chrono DateTime to bson DateTime
fn to_bson_datetime(dt: DateTime<Utc>) -> bson::DateTime {
    bson::DateTime::from_chrono(dt)
}

/// Repository for transaction operations
pub struct TransactionsRepo {
    pub db: DbClient,
}

impl TransactionsRepo {
    pub fn new(db: DbClient) -> Self {
        Self { db }
    }

    /// Insert a new transaction record
    pub async fn insert(&self, transaction: &TransactionDoc) -> AppResult<()> {
        let collection = self.db.collection::<TransactionDoc>("transactions");
        collection.insert_one(transaction).await?;
        Ok(())
    }

    /// Log a completed transaction
    #[allow(clippy::too_many_arguments)]
    pub async fn log_transaction(
        &self,
        wallet_address: &str,
        api_domain: &str,
        endpoint: &str,
        method: &str,
        cost_usd: f64,
        cost_raw: &str,
        currency: &str,
        recipient_address: &str,
        network: &str,
        tx_hash: &str,
        payment_proof: &str,
        latency_ms: u64,
        request_tag: Option<String>,
    ) -> AppResult<()> {
        let transaction = TransactionDoc {
            id: None,
            wallet_address: wallet_address.to_string(),
            api_domain: api_domain.to_string(),
            endpoint: endpoint.to_string(),
            method: method.to_string(),
            cost_usd,
            cost_raw: cost_raw.to_string(),
            currency: currency.to_string(),
            recipient_address: recipient_address.to_string(),
            network: network.to_string(),
            tx_hash: tx_hash.to_string(),
            payment_proof: payment_proof.to_string(),
            timestamp: Utc::now(),
            latency_ms,
            request_tag,
            status: TransactionStatus::Completed,
        };

        self.insert(&transaction).await
    }

    /// Get transactions for a wallet with pagination
    pub async fn list_by_wallet(
        &self,
        wallet_address: &str,
        limit: i64,
        offset: u64,
    ) -> AppResult<Vec<TransactionDoc>> {
        let collection = self.db.collection::<TransactionDoc>("transactions");

        let cursor = collection
            .find(doc! { "wallet_address": wallet_address })
            .sort(doc! { "timestamp": -1 })
            .skip(offset)
            .limit(limit)
            .await?;

        let transactions: Vec<TransactionDoc> = cursor.try_collect().await?;
        Ok(transactions)
    }

    /// Get transactions for a specific API domain
    pub async fn list_by_api(
        &self,
        wallet_address: &str,
        api_domain: &str,
        limit: i64,
    ) -> AppResult<Vec<TransactionDoc>> {
        let collection = self.db.collection::<TransactionDoc>("transactions");

        let cursor = collection
            .find(doc! {
                "wallet_address": wallet_address,
                "api_domain": api_domain
            })
            .sort(doc! { "timestamp": -1 })
            .limit(limit)
            .await?;

        let transactions: Vec<TransactionDoc> = cursor.try_collect().await?;
        Ok(transactions)
    }

    /// Get transactions in a time range
    pub async fn list_by_time_range(
        &self,
        wallet_address: &str,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
        limit: i64,
    ) -> AppResult<Vec<TransactionDoc>> {
        let collection = self.db.collection::<TransactionDoc>("transactions");

        let cursor = collection
            .find(doc! {
                "wallet_address": wallet_address,
                "timestamp": {
                    "$gte": to_bson_datetime(start),
                    "$lt": to_bson_datetime(end)
                }
            })
            .sort(doc! { "timestamp": -1 })
            .limit(limit)
            .await?;

        let transactions: Vec<TransactionDoc> = cursor.try_collect().await?;
        Ok(transactions)
    }

    /// Count transactions for a wallet
    pub async fn count_by_wallet(&self, wallet_address: &str) -> AppResult<u64> {
        let collection = self.db.collection::<TransactionDoc>("transactions");
        let count = collection
            .count_documents(doc! { "wallet_address": wallet_address })
            .await?;
        Ok(count)
    }

    /// Get total spend for a wallet
    pub async fn get_total_spend(&self, wallet_address: &str) -> AppResult<f64> {
        let collection = self.db.collection::<mongodb::bson::Document>("transactions");

        let pipeline = vec![
            doc! { "$match": { "wallet_address": wallet_address, "status": "completed" } },
            doc! { "$group": { "_id": null, "total": { "$sum": "$cost_usd" } } },
        ];

        let mut cursor = collection.aggregate(pipeline).await?;

        if let Some(result) = cursor.try_next().await? {
            Ok(result.get_f64("total").unwrap_or(0.0))
        } else {
            Ok(0.0)
        }
    }

    /// Get spend for a wallet + API since a given time
    pub async fn get_spend_since(
        &self,
        wallet_address: &str,
        api_domain: &str,
        since: DateTime<Utc>,
    ) -> AppResult<f64> {
        // Query all transactions for this wallet+API
        let collection = self.db.collection::<TransactionDoc>("transactions");
        
        let filter = doc! {
            "wallet_address": wallet_address,
            "api_domain": api_domain
        };
        
        let mut cursor = collection.find(filter).await?;
        let mut total = 0.0;
        
        while let Some(tx) = cursor.try_next().await? {
            // Filter by timestamp in code (more reliable than MongoDB date comparison)
            if tx.timestamp >= since {
                total += tx.cost_usd;
            }
        }
        
        Ok(total)
    }
}
