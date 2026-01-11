use chrono::{DateTime, Utc};
use mongodb::bson::oid::ObjectId;
use serde::{Deserialize, Serialize};

// ============== Budget Policies ==============

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BudgetPolicyDoc {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub wallet_address: String,
    pub policies: Vec<Policy>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl BudgetPolicyDoc {
    pub fn new(wallet_address: String) -> Self {
        let now = Utc::now();
        Self {
            id: None,
            wallet_address,
            policies: Vec::new(),
            created_at: now,
            updated_at: now,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Policy {
    pub id: String,
    pub scope: PolicyScope,
    pub limits: PolicyLimits,
    pub action: PolicyAction,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PolicyScope {
    Domain { domain: String },
    Endpoint { domain: String, path_prefix: String },
    CatchAll,
}

impl PolicyScope {
    pub fn matches(&self, api_domain: &str, _endpoint: Option<&str>) -> bool {
        match self {
            PolicyScope::Domain { domain } => domain == api_domain,
            PolicyScope::Endpoint { domain, path_prefix } => {
                if domain != api_domain {
                    return false;
                }
                // If endpoint provided, check prefix match
                if let Some(ep) = _endpoint {
                    ep.starts_with(path_prefix)
                } else {
                    true
                }
            }
            PolicyScope::CatchAll => true,
        }
    }

    /// Returns specificity score for policy ordering (higher = more specific)
    pub fn specificity(&self) -> u8 {
        match self {
            PolicyScope::Endpoint { .. } => 3,
            PolicyScope::Domain { .. } => 2,
            PolicyScope::CatchAll => 1,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PolicyLimits {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub per_request_usd: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub daily_usd: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub weekly_usd: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub monthly_usd: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum PolicyAction {
    Block,
    Warn,
}

// ============== Transactions ==============

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransactionDoc {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub wallet_address: String,
    pub api_domain: String,
    pub endpoint: String,
    pub method: String,

    pub cost_usd: f64,
    pub cost_raw: String,
    pub currency: String,
    pub recipient_address: String,
    pub network: String,

    pub tx_hash: String,
    pub payment_proof: String,

    pub timestamp: DateTime<Utc>,
    pub latency_ms: u64,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub request_tag: Option<String>,
    pub status: TransactionStatus,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum TransactionStatus {
    Completed,
    Failed,
}

// ============== Spend Aggregates ==============

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpendAggregateDoc {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub wallet_address: String,
    pub api_domain: String, // or "_total" for cross-API aggregate

    pub period_type: PeriodType,
    pub period_start: DateTime<Utc>,
    pub period_end: DateTime<Utc>,

    pub total_usd: f64,
    pub transaction_count: u64,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub by_endpoint: Option<std::collections::HashMap<String, EndpointSpend>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EndpointSpend {
    pub total_usd: f64,
    pub count: u64,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum PeriodType {
    Daily,
    Weekly,
    Monthly,
}

impl PeriodType {
    /// Get the start of the current period for this period type
    pub fn current_period_start(&self) -> DateTime<Utc> {
        use chrono::{Datelike, Duration};
        let now = Utc::now();
        let today = now.date_naive();

        match self {
            PeriodType::Daily => {
                today.and_hms_opt(0, 0, 0).unwrap().and_utc()
            }
            PeriodType::Weekly => {
                // Start of week (Monday)
                let days_since_monday = today.weekday().num_days_from_monday();
                let monday = today - Duration::days(days_since_monday as i64);
                monday.and_hms_opt(0, 0, 0).unwrap().and_utc()
            }
            PeriodType::Monthly => {
                today
                    .with_day(1)
                    .unwrap()
                    .and_hms_opt(0, 0, 0)
                    .unwrap()
                    .and_utc()
            }
        }
    }

    /// Get the end of the current period for this period type
    pub fn current_period_end(&self) -> DateTime<Utc> {
        use chrono::{Datelike, Duration};
        let now = Utc::now();
        let today = now.date_naive();

        match self {
            PeriodType::Daily => {
                (today + Duration::days(1))
                    .and_hms_opt(0, 0, 0)
                    .unwrap()
                    .and_utc()
            }
            PeriodType::Weekly => {
                let days_since_monday = today.weekday().num_days_from_monday();
                let next_monday = today + Duration::days((7 - days_since_monday) as i64);
                next_monday.and_hms_opt(0, 0, 0).unwrap().and_utc()
            }
            PeriodType::Monthly => {
                let next_month = if today.month() == 12 {
                    today.with_year(today.year() + 1).unwrap().with_month(1).unwrap()
                } else {
                    today.with_month(today.month() + 1).unwrap()
                };
                next_month
                    .with_day(1)
                    .unwrap()
                    .and_hms_opt(0, 0, 0)
                    .unwrap()
                    .and_utc()
            }
        }
    }
}

// ============== Denials ==============

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DenialDoc {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub wallet_address: String,
    pub api_domain: String,
    pub endpoint: String,

    pub requested_amount_usd: f64,

    pub denial_reason: DenialReason,
    pub policy_id: String,

    pub limit_type: String,
    pub limit_amount: f64,
    pub current_spend: f64,

    pub timestamp: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum DenialReason {
    DailyLimitExceeded,
    WeeklyLimitExceeded,
    MonthlyLimitExceeded,
    PerRequestExceeded,
    InsufficientBalance,
}

impl std::fmt::Display for DenialReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DenialReason::DailyLimitExceeded => write!(f, "daily_limit_exceeded"),
            DenialReason::WeeklyLimitExceeded => write!(f, "weekly_limit_exceeded"),
            DenialReason::MonthlyLimitExceeded => write!(f, "monthly_limit_exceeded"),
            DenialReason::PerRequestExceeded => write!(f, "per_request_exceeded"),
            DenialReason::InsufficientBalance => write!(f, "insufficient_balance"),
        }
    }
}

// ============== Known APIs ==============

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnownApiDoc {
    #[serde(rename = "_id", skip_serializing_if = "Option::is_none")]
    pub id: Option<ObjectId>,
    pub domain: String,
    pub name: String,
    pub description: String,
    pub category: ApiCategory,

    pub pricing: ApiPricing,
    pub endpoints: Vec<ApiEndpoint>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub docs_url: Option<String>,

    pub is_verified: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_seen: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ApiCategory {
    Data,
    Ai,
    Compute,
    Productivity,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiPricing {
    pub typical_range: String,
    pub currency: String,
    pub networks: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiEndpoint {
    pub path: String,
    pub avg_price_usd: f64,
}
