use crate::config::BudgetSettings;
use crate::db::models::{DenialReason, PeriodType, Policy, PolicyAction};
use crate::db::policies_repo::PoliciesRepo;
use crate::db::aggregates_repo::AggregatesRepo;
use crate::db::transactions_repo::TransactionsRepo;
use crate::error::AppResult;

/// Result of a budget check
#[derive(Debug, Clone)]
pub enum BudgetResult {
    /// Payment is allowed
    Allowed,
    /// Payment is allowed but approaching limit
    AllowedWithWarning { message: String },
    /// Payment is denied due to budget limit
    Denied {
        reason: DenialReason,
        policy_id: String,
        limit_type: String,
        limit_amount: f64,
        current_spend: f64,
    },
}

/// Budget checker service
pub struct BudgetChecker {
    policies_repo: PoliciesRepo,
    #[allow(dead_code)]
    aggregates_repo: AggregatesRepo,
    transactions_repo: TransactionsRepo,
    settings: BudgetSettings,
}

impl BudgetChecker {
    pub fn new(
        policies_repo: PoliciesRepo,
        aggregates_repo: AggregatesRepo,
        transactions_repo: TransactionsRepo,
        settings: BudgetSettings,
    ) -> Self {
        Self {
            policies_repo,
            aggregates_repo,
            transactions_repo,
            settings,
        }
    }

    /// Get spend from transactions collection
    async fn get_spend_since(
        &self,
        wallet_address: &str,
        api_domain: &str,
        since: chrono::DateTime<chrono::Utc>,
    ) -> f64 {
        match self.transactions_repo
            .get_spend_since(wallet_address, api_domain, since)
            .await
        {
            Ok(spend) => {
                tracing::info!(
                    wallet = %wallet_address,
                    api = %api_domain,
                    since = %since,
                    spend = %spend,
                    "Calculated spend from transactions"
                );
                spend
            }
            Err(e) => {
                tracing::error!(error = %e, "Failed to get spend, defaulting to 0");
                0.0
            }
        }
    }

    /// Check if a payment is allowed given the user's policies and current spend
    pub async fn check(
        &self,
        wallet_address: &str,
        api_domain: &str,
        endpoint: Option<&str>,
        amount_usd: f64,
    ) -> AppResult<BudgetResult> {
        // Get user's policies
        let policy_doc = self.policies_repo.get_by_wallet(wallet_address).await?;

        let Some(policy_doc) = policy_doc else {
            // No policies configured = allow everything
            tracing::debug!(
                wallet = %wallet_address,
                "No policies configured, allowing payment"
            );
            return Ok(BudgetResult::Allowed);
        };

        // Find matching policy (most specific first)
        tracing::info!(
            wallet = %wallet_address,
            api = %api_domain,
            num_policies = policy_doc.policies.len(),
            "Looking for matching policy"
        );

        let matching_policy = self.find_matching_policy(&policy_doc.policies, api_domain, endpoint);

        let Some(policy) = matching_policy else {
            // No matching policy = allow
            tracing::info!(
                wallet = %wallet_address,
                api = %api_domain,
                "No matching policy, allowing payment"
            );
            return Ok(BudgetResult::Allowed);
        };

        tracing::info!(
            wallet = %wallet_address,
            api = %api_domain,
            policy_id = %policy.id,
            daily_limit = ?policy.limits.daily_usd,
            "Found matching policy, checking budget"
        );

        // Check per-request limit
        if let Some(max_per_request) = policy.limits.per_request_usd {
            if amount_usd > max_per_request {
                return Ok(BudgetResult::Denied {
                    reason: DenialReason::PerRequestExceeded,
                    policy_id: policy.id.clone(),
                    limit_type: "per_request".into(),
                    limit_amount: max_per_request,
                    current_spend: 0.0,
                });
            }
        }

        // Check daily limit
        if let Some(daily_limit) = policy.limits.daily_usd {
            let period_start = PeriodType::Daily.current_period_start();
            let current_daily = self.get_spend_since(wallet_address, api_domain, period_start).await;

            tracing::debug!(
                wallet = %wallet_address,
                api = %api_domain,
                current = %current_daily,
                limit = %daily_limit,
                "Checking daily budget"
            );

            if current_daily + amount_usd > daily_limit {
                return Ok(BudgetResult::Denied {
                    reason: DenialReason::DailyLimitExceeded,
                    policy_id: policy.id.clone(),
                    limit_type: "daily".into(),
                    limit_amount: daily_limit,
                    current_spend: current_daily,
                });
            }

            // Check warning threshold
            if policy.action == PolicyAction::Block {
                let threshold = daily_limit * self.settings.warning_threshold;
                if current_daily + amount_usd > threshold {
                    return Ok(BudgetResult::AllowedWithWarning {
                        message: format!(
                            "Approaching daily limit on {}: ${:.2}/${:.2}",
                            api_domain,
                            current_daily + amount_usd,
                            daily_limit
                        ),
                    });
                }
            }
        }

        // Check weekly limit
        if let Some(weekly_limit) = policy.limits.weekly_usd {
            let period_start = PeriodType::Weekly.current_period_start();
            let current_weekly = self.get_spend_since(wallet_address, api_domain, period_start).await;

            if current_weekly + amount_usd > weekly_limit {
                return Ok(BudgetResult::Denied {
                    reason: DenialReason::WeeklyLimitExceeded,
                    policy_id: policy.id.clone(),
                    limit_type: "weekly".into(),
                    limit_amount: weekly_limit,
                    current_spend: current_weekly,
                });
            }

            // Check warning threshold
            if policy.action == PolicyAction::Block {
                let threshold = weekly_limit * self.settings.warning_threshold;
                if current_weekly + amount_usd > threshold {
                    return Ok(BudgetResult::AllowedWithWarning {
                        message: format!(
                            "Approaching weekly limit on {}: ${:.2}/${:.2}",
                            api_domain,
                            current_weekly + amount_usd,
                            weekly_limit
                        ),
                    });
                }
            }
        }

        // Check monthly limit
        if let Some(monthly_limit) = policy.limits.monthly_usd {
            let period_start = PeriodType::Monthly.current_period_start();
            let current_monthly = self.get_spend_since(wallet_address, api_domain, period_start).await;

            if current_monthly + amount_usd > monthly_limit {
                return Ok(BudgetResult::Denied {
                    reason: DenialReason::MonthlyLimitExceeded,
                    policy_id: policy.id.clone(),
                    limit_type: "monthly".into(),
                    limit_amount: monthly_limit,
                    current_spend: current_monthly,
                });
            }

            // Check warning threshold
            if policy.action == PolicyAction::Block {
                let threshold = monthly_limit * self.settings.warning_threshold;
                if current_monthly + amount_usd > threshold {
                    return Ok(BudgetResult::AllowedWithWarning {
                        message: format!(
                            "Approaching monthly limit on {}: ${:.2}/${:.2}",
                            api_domain,
                            current_monthly + amount_usd,
                            monthly_limit
                        ),
                    });
                }
            }
        }

        Ok(BudgetResult::Allowed)
    }

    /// Find the most specific matching policy for a given API domain and endpoint
    fn find_matching_policy<'a>(
        &self,
        policies: &'a [Policy],
        api_domain: &str,
        endpoint: Option<&str>,
    ) -> Option<&'a Policy> {
        policies
            .iter()
            .filter(|p| p.enabled && p.scope.matches(api_domain, endpoint))
            .max_by_key(|p| p.scope.specificity())
    }
}

/// Alert service for budget notifications
pub struct AlertService {
    // TODO: Add notification channels (email, webhook, etc.)
}

impl AlertService {
    pub fn new() -> Self {
        Self {}
    }

    /// Send a warning notification
    pub async fn send_warning(&self, wallet_address: &str, message: &str) -> AppResult<()> {
        // For now, just log. In production, integrate with notification service.
        tracing::warn!(
            wallet = %wallet_address,
            message = %message,
            "Budget warning triggered"
        );

        // TODO: Send email, webhook, push notification, etc.

        Ok(())
    }

    /// Send an alert when a transaction is denied
    pub async fn send_denial_alert(
        &self,
        wallet_address: &str,
        api_domain: &str,
        reason: &DenialReason,
        limit_amount: f64,
        current_spend: f64,
    ) -> AppResult<()> {
        tracing::warn!(
            wallet = %wallet_address,
            api = %api_domain,
            reason = %reason,
            limit = %limit_amount,
            current = %current_spend,
            "Transaction denied due to budget limit"
        );

        // TODO: Send notification

        Ok(())
    }
}

impl Default for AlertService {
    fn default() -> Self {
        Self::new()
    }
}
