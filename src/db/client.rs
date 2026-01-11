use mongodb::{options::ClientOptions, Client, Database};

use crate::config::MongoDbSettings;
use crate::error::AppResult;

/// MongoDB client wrapper
#[derive(Clone)]
pub struct DbClient {
    client: Client,
    database: Database,
}

impl DbClient {
    /// Create a new database client from settings
    pub async fn new(settings: &MongoDbSettings) -> AppResult<Self> {
        let client_options = ClientOptions::parse(&settings.uri).await?;
        let client = Client::with_options(client_options)?;
        let database = client.database(&settings.database);

        // Verify connection
        client
            .database("admin")
            .run_command(mongodb::bson::doc! { "ping": 1 })
            .await?;

        tracing::info!(
            "Connected to MongoDB: {} / {}",
            settings.uri,
            settings.database
        );

        Ok(Self { client, database })
    }

    /// Get the underlying database handle
    pub fn database(&self) -> &Database {
        &self.database
    }

    /// Get the underlying client
    pub fn client(&self) -> &Client {
        &self.client
    }

    /// Get a typed collection
    pub fn collection<T: Send + Sync>(&self, name: &str) -> mongodb::Collection<T> {
        self.database.collection(name)
    }

    /// Create indexes for all collections
    pub async fn create_indexes(&self) -> AppResult<()> {
        use mongodb::bson::doc;
        use mongodb::IndexModel;

        // budget_policies: unique index on wallet_address
        let policies_collection = self.collection::<mongodb::bson::Document>("budget_policies");
        policies_collection
            .create_index(
                IndexModel::builder()
                    .keys(doc! { "wallet_address": 1 })
                    .options(
                        mongodb::options::IndexOptions::builder()
                            .unique(true)
                            .build(),
                    )
                    .build(),
            )
            .await?;

        // transactions: indexes for common queries
        let transactions_collection = self.collection::<mongodb::bson::Document>("transactions");
        transactions_collection
            .create_index(
                IndexModel::builder()
                    .keys(doc! { "wallet_address": 1 })
                    .build(),
            )
            .await?;
        transactions_collection
            .create_index(
                IndexModel::builder()
                    .keys(doc! { "api_domain": 1 })
                    .build(),
            )
            .await?;
        transactions_collection
            .create_index(
                IndexModel::builder()
                    .keys(doc! { "timestamp": -1 })
                    .build(),
            )
            .await?;
        transactions_collection
            .create_index(
                IndexModel::builder()
                    .keys(doc! { "wallet_address": 1, "api_domain": 1, "timestamp": -1 })
                    .build(),
            )
            .await?;

        // spend_aggregates: compound index for fast lookups
        let aggregates_collection = self.collection::<mongodb::bson::Document>("spend_aggregates");
        aggregates_collection
            .create_index(
                IndexModel::builder()
                    .keys(doc! {
                        "wallet_address": 1,
                        "api_domain": 1,
                        "period_type": 1,
                        "period_start": 1
                    })
                    .options(
                        mongodb::options::IndexOptions::builder()
                            .unique(true)
                            .build(),
                    )
                    .build(),
            )
            .await?;

        // denials: indexes for analytics
        let denials_collection = self.collection::<mongodb::bson::Document>("denials");
        denials_collection
            .create_index(
                IndexModel::builder()
                    .keys(doc! { "wallet_address": 1 })
                    .build(),
            )
            .await?;
        denials_collection
            .create_index(
                IndexModel::builder()
                    .keys(doc! { "timestamp": -1 })
                    .build(),
            )
            .await?;

        // known_apis: unique index on domain
        let apis_collection = self.collection::<mongodb::bson::Document>("known_apis");
        apis_collection
            .create_index(
                IndexModel::builder()
                    .keys(doc! { "domain": 1 })
                    .options(
                        mongodb::options::IndexOptions::builder()
                            .unique(true)
                            .build(),
                    )
                    .build(),
            )
            .await?;
        apis_collection
            .create_index(
                IndexModel::builder()
                    .keys(doc! { "category": 1 })
                    .build(),
            )
            .await?;

        tracing::info!("Created MongoDB indexes");
        Ok(())
    }
}
