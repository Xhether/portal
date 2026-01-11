use chrono::Utc;
use mongodb::bson::doc;

use crate::db::{DbClient, BudgetPolicyDoc, Policy};
use crate::error::{AppError, AppResult};

/// Repository for budget policy operations
pub struct PoliciesRepo {
    pub db: DbClient,
}

impl PoliciesRepo {
    pub fn new(db: DbClient) -> Self {
        Self { db }
    }

    /// Get policies for a wallet address
    pub async fn get_by_wallet(&self, wallet_address: &str) -> AppResult<Option<BudgetPolicyDoc>> {
        let collection = self.db.collection::<BudgetPolicyDoc>("budget_policies");
        
        let doc = collection
            .find_one(doc! { "wallet_address": wallet_address })
            .await?;
        
        Ok(doc)
    }

    /// Create or update the entire policy document for a wallet
    pub async fn upsert(&self, policy_doc: &BudgetPolicyDoc) -> AppResult<()> {
        let collection = self.db.collection::<BudgetPolicyDoc>("budget_policies");
        
        let mut doc = policy_doc.clone();
        doc.updated_at = Utc::now();
        
        collection
            .replace_one(
                doc! { "wallet_address": &policy_doc.wallet_address },
                &doc,
            )
            .upsert(true)
            .await?;
        
        Ok(())
    }

    /// Add a single policy to a wallet's policy list
    pub async fn add_policy(&self, wallet_address: &str, policy: Policy) -> AppResult<()> {
        let collection = self.db.collection::<BudgetPolicyDoc>("budget_policies");
        
        // First, try to get existing doc
        let existing = self.get_by_wallet(wallet_address).await?;
        
        match existing {
            Some(mut doc) => {
                // Check for duplicate policy id
                if doc.policies.iter().any(|p| p.id == policy.id) {
                    return Err(AppError::BadRequest(format!(
                        "Policy with id {} already exists",
                        policy.id
                    )));
                }
                
                doc.policies.push(policy);
                doc.updated_at = Utc::now();
                
                collection
                    .replace_one(doc! { "wallet_address": wallet_address }, &doc)
                    .await?;
            }
            None => {
                // Create new document
                let doc = BudgetPolicyDoc {
                    id: None,
                    wallet_address: wallet_address.to_string(),
                    policies: vec![policy],
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                };
                
                collection.insert_one(&doc).await?;
            }
        }
        
        Ok(())
    }

    /// Update a specific policy by its ID
    pub async fn update_policy(
        &self,
        wallet_address: &str,
        policy_id: &str,
        updated_policy: Policy,
    ) -> AppResult<()> {
        let mut doc = self
            .get_by_wallet(wallet_address)
            .await?
            .ok_or_else(|| AppError::NotFound("Wallet policies not found".into()))?;
        
        let policy_index = doc
            .policies
            .iter()
            .position(|p| p.id == policy_id)
            .ok_or_else(|| AppError::PolicyNotFound(policy_id.into()))?;
        
        doc.policies[policy_index] = updated_policy;
        doc.updated_at = Utc::now();
        
        let collection = self.db.collection::<BudgetPolicyDoc>("budget_policies");
        collection
            .replace_one(doc! { "wallet_address": wallet_address }, &doc)
            .await?;
        
        Ok(())
    }

    /// Delete a specific policy by its ID
    pub async fn delete_policy(&self, wallet_address: &str, policy_id: &str) -> AppResult<()> {
        let mut doc = self
            .get_by_wallet(wallet_address)
            .await?
            .ok_or_else(|| AppError::NotFound("Wallet policies not found".into()))?;
        
        let original_len = doc.policies.len();
        doc.policies.retain(|p| p.id != policy_id);
        
        if doc.policies.len() == original_len {
            return Err(AppError::PolicyNotFound(policy_id.into()));
        }
        
        doc.updated_at = Utc::now();
        
        let collection = self.db.collection::<BudgetPolicyDoc>("budget_policies");
        collection
            .replace_one(doc! { "wallet_address": wallet_address }, &doc)
            .await?;
        
        Ok(())
    }

    /// Toggle a policy's enabled status
    pub async fn toggle_policy(
        &self,
        wallet_address: &str,
        policy_id: &str,
        enabled: bool,
    ) -> AppResult<()> {
        let mut doc = self
            .get_by_wallet(wallet_address)
            .await?
            .ok_or_else(|| AppError::NotFound("Wallet policies not found".into()))?;
        
        let policy = doc
            .policies
            .iter_mut()
            .find(|p| p.id == policy_id)
            .ok_or_else(|| AppError::PolicyNotFound(policy_id.into()))?;
        
        policy.enabled = enabled;
        doc.updated_at = Utc::now();
        
        let collection = self.db.collection::<BudgetPolicyDoc>("budget_policies");
        collection
            .replace_one(doc! { "wallet_address": wallet_address }, &doc)
            .await?;
        
        Ok(())
    }
}
