use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::db::models::{Policy, PolicyAction, PolicyLimits, PolicyScope};
use crate::db::policies_repo::PoliciesRepo;
use crate::error::{AppError, AppResult};
use crate::proxy::handler::AppState;

/// Response for GET /api/policies/:wallet
#[derive(Debug, Serialize)]
pub struct PoliciesResponse {
    pub wallet_address: String,
    pub policies: Vec<PolicyResponse>,
}

#[derive(Debug, Serialize)]
pub struct PolicyResponse {
    pub id: String,
    pub scope: PolicyScope,
    pub limits: PolicyLimits,
    pub action: String,
    pub enabled: bool,
}

impl From<&Policy> for PolicyResponse {
    fn from(p: &Policy) -> Self {
        Self {
            id: p.id.clone(),
            scope: p.scope.clone(),
            limits: p.limits.clone(),
            action: match p.action {
                PolicyAction::Block => "block".to_string(),
                PolicyAction::Warn => "warn".to_string(),
            },
            enabled: p.enabled,
        }
    }
}

/// Get all policies for a wallet
pub async fn get_policies(
    State(state): State<Arc<AppState>>,
    Path(wallet_address): Path<String>,
) -> AppResult<Json<PoliciesResponse>> {
    let policies_repo = PoliciesRepo::new(state.db.clone());
    
    let doc = policies_repo.get_by_wallet(&wallet_address).await?;
    
    let policies = doc
        .map(|d| d.policies.iter().map(PolicyResponse::from).collect())
        .unwrap_or_default();
    
    Ok(Json(PoliciesResponse {
        wallet_address,
        policies,
    }))
}

/// Request body for creating a policy
#[derive(Debug, Deserialize)]
pub struct CreatePolicyRequest {
    pub scope: CreatePolicyScope,
    pub limits: PolicyLimits,
    #[serde(default = "default_action")]
    pub action: String,
    #[serde(default = "default_enabled")]
    pub enabled: bool,
}

fn default_action() -> String {
    "block".to_string()
}

fn default_enabled() -> bool {
    true
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum CreatePolicyScope {
    Domain { domain: String },
    Endpoint { domain: String, path_prefix: String },
    CatchAll,
}

impl From<CreatePolicyScope> for PolicyScope {
    fn from(s: CreatePolicyScope) -> Self {
        match s {
            CreatePolicyScope::Domain { domain } => PolicyScope::Domain { domain },
            CreatePolicyScope::Endpoint { domain, path_prefix } => {
                PolicyScope::Endpoint { domain, path_prefix }
            }
            CreatePolicyScope::CatchAll => PolicyScope::CatchAll,
        }
    }
}

/// Create a new policy
pub async fn create_policy(
    State(state): State<Arc<AppState>>,
    Path(wallet_address): Path<String>,
    Json(body): Json<CreatePolicyRequest>,
) -> AppResult<(StatusCode, Json<PolicyResponse>)> {
    let policies_repo = PoliciesRepo::new(state.db.clone());
    
    let policy_id = format!("policy_{}", uuid::Uuid::new_v4());
    
    let action = match body.action.as_str() {
        "warn" => PolicyAction::Warn,
        _ => PolicyAction::Block,
    };
    
    let policy = Policy {
        id: policy_id.clone(),
        scope: body.scope.into(),
        limits: body.limits,
        action,
        enabled: body.enabled,
    };
    
    policies_repo.add_policy(&wallet_address, policy.clone()).await?;
    
    Ok((StatusCode::CREATED, Json(PolicyResponse::from(&policy))))
}

/// Request body for updating a policy
#[derive(Debug, Deserialize)]
pub struct UpdatePolicyRequest {
    pub scope: Option<CreatePolicyScope>,
    pub limits: Option<PolicyLimits>,
    pub action: Option<String>,
    pub enabled: Option<bool>,
}

/// Update an existing policy
pub async fn update_policy(
    State(state): State<Arc<AppState>>,
    Path((wallet_address, policy_id)): Path<(String, String)>,
    Json(body): Json<UpdatePolicyRequest>,
) -> AppResult<Json<PolicyResponse>> {
    let policies_repo = PoliciesRepo::new(state.db.clone());
    
    // Get existing policy
    let doc = policies_repo
        .get_by_wallet(&wallet_address)
        .await?
        .ok_or_else(|| AppError::NotFound("Wallet policies not found".into()))?;
    
    let existing = doc
        .policies
        .iter()
        .find(|p| p.id == policy_id)
        .ok_or_else(|| AppError::PolicyNotFound(policy_id.clone()))?;
    
    // Build updated policy
    let updated = Policy {
        id: policy_id.clone(),
        scope: body.scope.map(Into::into).unwrap_or_else(|| existing.scope.clone()),
        limits: body.limits.unwrap_or_else(|| existing.limits.clone()),
        action: body.action.map(|a| {
            if a == "warn" { PolicyAction::Warn } else { PolicyAction::Block }
        }).unwrap_or_else(|| existing.action.clone()),
        enabled: body.enabled.unwrap_or(existing.enabled),
    };
    
    policies_repo.update_policy(&wallet_address, &policy_id, updated.clone()).await?;
    
    Ok(Json(PolicyResponse::from(&updated)))
}

/// Delete a policy
pub async fn delete_policy(
    State(state): State<Arc<AppState>>,
    Path((wallet_address, policy_id)): Path<(String, String)>,
) -> AppResult<StatusCode> {
    let policies_repo = PoliciesRepo::new(state.db.clone());
    
    policies_repo.delete_policy(&wallet_address, &policy_id).await?;
    
    Ok(StatusCode::NO_CONTENT)
}

/// Toggle a policy's enabled status
pub async fn toggle_policy(
    State(state): State<Arc<AppState>>,
    Path((wallet_address, policy_id)): Path<(String, String)>,
    Json(body): Json<TogglePolicyRequest>,
) -> AppResult<StatusCode> {
    let policies_repo = PoliciesRepo::new(state.db.clone());
    
    policies_repo.toggle_policy(&wallet_address, &policy_id, body.enabled).await?;
    
    Ok(StatusCode::OK)
}

#[derive(Debug, Deserialize)]
pub struct TogglePolicyRequest {
    pub enabled: bool,
}
