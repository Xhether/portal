use chrono::Utc;
use mongodb::bson::doc;

use crate::db::{DbClient, PeriodType, SpendAggregateDoc};
use crate::error::AppResult;

/// Convert chrono DateTime to bson DateTime
fn to_bson_datetime(dt: chrono::DateTime<Utc>) -> bson::DateTime {
    bson::DateTime::from_chrono(dt)
}

/// Repository for spend aggregate operations
pub struct AggregatesRepo {
    pub db: DbClient,
}

impl AggregatesRepo {
    pub fn new(db: DbClient) -> Self {
        Self { db }
    }

    /// Get current spend for a wallet + API combination in a specific period
    pub async fn get_spend(
        &self,
        wallet_address: &str,
        api_domain: &str,
        period_type: PeriodType,
    ) -> AppResult<f64> {
        let collection = self.db.collection::<SpendAggregateDoc>("spend_aggregates");
        
        let period_start = to_bson_datetime(period_type.current_period_start());
        
        let doc = collection
            .find_one(doc! {
                "wallet_address": wallet_address,
                "api_domain": api_domain,
                "period_type": bson::to_bson(&period_type)?,
                "period_start": period_start
            })
            .await?;
        
        Ok(doc.map(|d| d.total_usd).unwrap_or(0.0))
    }

    /// Get total spend across all APIs for a wallet in a specific period
    pub async fn get_total_spend(
        &self,
        wallet_address: &str,
        period_type: PeriodType,
    ) -> AppResult<f64> {
        self.get_spend(wallet_address, "_total", period_type).await
    }

    /// Increment spend for a wallet + API combination
    /// Also updates the _total aggregate
    pub async fn increment_spend(
        &self,
        wallet_address: &str,
        api_domain: &str,
        amount_usd: f64,
        endpoint: Option<&str>,
    ) -> AppResult<()> {
        // Update for each period type
        for period_type in [PeriodType::Daily, PeriodType::Weekly, PeriodType::Monthly] {
            // Update API-specific aggregate
            self.increment_single(wallet_address, api_domain, period_type, amount_usd, endpoint)
                .await?;
            
            // Update total aggregate
            self.increment_single(wallet_address, "_total", period_type, amount_usd, None)
                .await?;
        }
        
        Ok(())
    }

    /// Increment a single aggregate document
    async fn increment_single(
        &self,
        wallet_address: &str,
        api_domain: &str,
        period_type: PeriodType,
        amount_usd: f64,
        endpoint: Option<&str>,
    ) -> AppResult<()> {
        let collection = self.db.collection::<SpendAggregateDoc>("spend_aggregates");
        
        let period_start = to_bson_datetime(period_type.current_period_start());
        let period_end = to_bson_datetime(period_type.current_period_end());
        
        // Build the update document
        let mut update = doc! {
            "$inc": {
                "total_usd": amount_usd,
                "transaction_count": 1_i64
            },
            "$setOnInsert": {
                "wallet_address": wallet_address,
                "api_domain": api_domain,
                "period_type": bson::to_bson(&period_type)?,
                "period_start": period_start.clone(),
                "period_end": period_end
            }
        };
        
        // If endpoint provided, also increment endpoint-specific stats
        if let Some(ep) = endpoint {
            let endpoint_key = format!("by_endpoint.{}", ep.replace('.', "_").replace('/', "_"));
            update.get_document_mut("$inc").unwrap().insert(
                format!("{}.total_usd", endpoint_key),
                amount_usd,
            );
            update.get_document_mut("$inc").unwrap().insert(
                format!("{}.count", endpoint_key),
                1_i64,
            );
        }
        
        collection
            .update_one(
                doc! {
                    "wallet_address": wallet_address,
                    "api_domain": api_domain,
                    "period_type": bson::to_bson(&period_type)?,
                    "period_start": period_start
                },
                update,
            )
            .upsert(true)
            .await?;
        
        Ok(())
    }

    /// Get spend breakdown by API for a wallet in current period
    pub async fn get_spend_by_api(
        &self,
        wallet_address: &str,
        period_type: PeriodType,
    ) -> AppResult<Vec<(String, f64, u64)>> {
        let collection = self.db.collection::<SpendAggregateDoc>("spend_aggregates");
        
        let period_start = to_bson_datetime(period_type.current_period_start());
        
        let mut cursor = collection
            .find(doc! {
                "wallet_address": wallet_address,
                "period_type": bson::to_bson(&period_type)?,
                "period_start": period_start,
                "api_domain": { "$ne": "_total" }
            })
            .await?;
        
        let mut results = Vec::new();
        use futures::TryStreamExt;
        while let Some(doc) = cursor.try_next().await? {
            results.push((doc.api_domain, doc.total_usd, doc.transaction_count));
        }
        
        // Sort by spend descending
        results.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        
        Ok(results)
    }

    /// Get historical spend data for charting
    pub async fn get_historical_spend(
        &self,
        wallet_address: &str,
        period_type: PeriodType,
        num_periods: i32,
    ) -> AppResult<Vec<SpendAggregateDoc>> {
        use chrono::Duration;
        use futures::TryStreamExt;
        
        let collection = self.db.collection::<SpendAggregateDoc>("spend_aggregates");
        
        // Calculate the earliest period start we're interested in
        let now = Utc::now();
        let earliest_start = match period_type {
            PeriodType::Daily => now - Duration::days(num_periods as i64),
            PeriodType::Weekly => now - Duration::weeks(num_periods as i64),
            PeriodType::Monthly => now - Duration::days(30 * num_periods as i64),
        };
        let earliest_start = to_bson_datetime(earliest_start);
        
        let cursor = collection
            .find(doc! {
                "wallet_address": wallet_address,
                "api_domain": "_total",
                "period_type": bson::to_bson(&period_type)?,
                "period_start": { "$gte": earliest_start }
            })
            .sort(doc! { "period_start": 1 })
            .await?;
        
        let results: Vec<SpendAggregateDoc> = cursor.try_collect().await?;
        Ok(results)
    }
}
