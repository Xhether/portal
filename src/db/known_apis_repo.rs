use chrono::Utc;
use futures::TryStreamExt;
use mongodb::bson::doc;

use crate::db::{ApiCategory, DbClient, KnownApiDoc};
use crate::error::AppResult;

/// Convert chrono DateTime to bson DateTime
fn to_bson_datetime(dt: chrono::DateTime<Utc>) -> bson::DateTime {
    bson::DateTime::from_chrono(dt)
}

/// Repository for known API registry operations
pub struct KnownApisRepo {
    db: DbClient,
}

impl KnownApisRepo {
    pub fn new(db: DbClient) -> Self {
        Self { db }
    }

    /// Get all known APIs
    pub async fn list_all(&self) -> AppResult<Vec<KnownApiDoc>> {
        let collection = self.db.collection::<KnownApiDoc>("known_apis");

        let cursor = collection
            .find(doc! {})
            .sort(doc! { "name": 1 })
            .await?;

        let apis: Vec<KnownApiDoc> = cursor.try_collect().await?;
        Ok(apis)
    }

    /// Get APIs by category
    pub async fn list_by_category(&self, category: ApiCategory) -> AppResult<Vec<KnownApiDoc>> {
        let collection = self.db.collection::<KnownApiDoc>("known_apis");

        let cursor = collection
            .find(doc! { "category": bson::to_bson(&category)? })
            .sort(doc! { "name": 1 })
            .await?;

        let apis: Vec<KnownApiDoc> = cursor.try_collect().await?;
        Ok(apis)
    }

    /// Get a specific API by domain
    pub async fn get_by_domain(&self, domain: &str) -> AppResult<Option<KnownApiDoc>> {
        let collection = self.db.collection::<KnownApiDoc>("known_apis");

        let api = collection
            .find_one(doc! { "domain": domain })
            .await?;

        Ok(api)
    }

    /// Upsert an API (create or update)
    pub async fn upsert(&self, api: &KnownApiDoc) -> AppResult<()> {
        let collection = self.db.collection::<KnownApiDoc>("known_apis");

        collection
            .replace_one(
                doc! { "domain": &api.domain },
                api,
            )
            .upsert(true)
            .await?;

        Ok(())
    }

    /// Update last_seen timestamp for an API
    pub async fn touch(&self, domain: &str) -> AppResult<()> {
        let collection = self.db.collection::<KnownApiDoc>("known_apis");

        collection
            .update_one(
                doc! { "domain": domain },
                doc! { "$set": { "last_seen": to_bson_datetime(Utc::now()) } },
            )
            .await?;

        Ok(())
    }

    /// Add or update an endpoint's average price
    pub async fn update_endpoint_price(
        &self,
        domain: &str,
        path: &str,
        price_usd: f64,
    ) -> AppResult<()> {
        let collection = self.db.collection::<KnownApiDoc>("known_apis");
        let now = to_bson_datetime(Utc::now());

        // First try to update existing endpoint
        let result = collection
            .update_one(
                doc! {
                    "domain": domain,
                    "endpoints.path": path
                },
                doc! {
                    "$set": {
                        "endpoints.$.avg_price_usd": price_usd,
                        "last_seen": now.clone()
                    }
                },
            )
            .await?;

        // If no endpoint matched, add it
        if result.modified_count == 0 {
            collection
                .update_one(
                    doc! { "domain": domain },
                    doc! {
                        "$push": {
                            "endpoints": {
                                "path": path,
                                "avg_price_usd": price_usd
                            }
                        },
                        "$set": { "last_seen": now }
                    },
                )
                .await?;
        }

        Ok(())
    }

    /// Search APIs by name or description
    pub async fn search(&self, query: &str) -> AppResult<Vec<KnownApiDoc>> {
        let collection = self.db.collection::<KnownApiDoc>("known_apis");

        // Simple regex search (for production, consider text indexes)
        let regex = format!("(?i){}", regex::escape(query));

        let cursor = collection
            .find(doc! {
                "$or": [
                    { "name": { "$regex": &regex } },
                    { "description": { "$regex": &regex } },
                    { "domain": { "$regex": &regex } }
                ]
            })
            .limit(20)
            .await?;

        let apis: Vec<KnownApiDoc> = cursor.try_collect().await?;
        Ok(apis)
    }
}
