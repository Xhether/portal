use axum::{
    extract::{Path, Query, State},
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::db::models::{ApiCategory, KnownApiDoc};
use crate::error::AppResult;
use crate::proxy::handler::AppState;

/// Response for known API list
#[derive(Debug, Serialize)]
pub struct KnownApisResponse {
    pub apis: Vec<KnownApiResponse>,
}

#[derive(Debug, Serialize)]
pub struct KnownApiResponse {
    pub domain: String,
    pub name: String,
    pub description: String,
    pub category: String,
    pub pricing: PricingInfo,
    pub endpoints: Vec<EndpointInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub docs_url: Option<String>,
    pub is_verified: bool,
}

#[derive(Debug, Serialize)]
pub struct PricingInfo {
    pub typical_range: String,
    pub currency: String,
    pub networks: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct EndpointInfo {
    pub path: String,
    pub avg_price_usd: f64,
}

impl From<KnownApiDoc> for KnownApiResponse {
    fn from(api: KnownApiDoc) -> Self {
        Self {
            domain: api.domain,
            name: api.name,
            description: api.description,
            category: format!("{:?}", api.category).to_lowercase(),
            pricing: PricingInfo {
                typical_range: api.pricing.typical_range,
                currency: api.pricing.currency,
                networks: api.pricing.networks,
            },
            endpoints: api
                .endpoints
                .into_iter()
                .map(|e| EndpointInfo {
                    path: e.path,
                    avg_price_usd: e.avg_price_usd,
                })
                .collect(),
            website: api.website,
            docs_url: api.docs_url,
            is_verified: api.is_verified,
        }
    }
}

/// Query params for API listing
#[derive(Debug, Deserialize)]
pub struct ListApisQuery {
    pub category: Option<String>,
    pub search: Option<String>,
}

/// List all known APIs
pub async fn list_known_apis(
    State(state): State<Arc<AppState>>,
    Query(query): Query<ListApisQuery>,
) -> AppResult<Json<KnownApisResponse>> {
    let apis = if let Some(search) = query.search {
        state.known_apis_repo.search(&search).await?
    } else if let Some(category) = query.category {
        let cat = match category.as_str() {
            "data" => ApiCategory::Data,
            "ai" => ApiCategory::Ai,
            "compute" => ApiCategory::Compute,
            "productivity" => ApiCategory::Productivity,
            _ => ApiCategory::Other,
        };
        state.known_apis_repo.list_by_category(cat).await?
    } else {
        state.known_apis_repo.list_all().await?
    };

    Ok(Json(KnownApisResponse {
        apis: apis.into_iter().map(Into::into).collect(),
    }))
}

/// Get a specific API by domain
pub async fn get_known_api(
    State(state): State<Arc<AppState>>,
    Path(domain): Path<String>,
) -> AppResult<Json<KnownApiResponse>> {
    let api = state
        .known_apis_repo
        .get_by_domain(&domain)
        .await?
        .ok_or_else(|| crate::error::AppError::NotFound(format!("API {} not found", domain)))?;

    Ok(Json(api.into()))
}
