use serde::{Deserialize, Serialize};

use crate::config::CdpSettings;
use crate::error::{AppError, AppResult};

/// CDP (Coinbase Developer Platform) client for Smart Account operations
/// 
/// This client communicates with a Node.js sidecar service that wraps the CDP SDK.
/// 
/// Architecture:
/// - Users create Smart Accounts (ERC-4337) via the frontend
/// - Users grant Spend Permissions to the gateway
/// - Gateway uses spend permissions to pay x402 APIs on user's behalf
/// 
/// References:
/// - Smart Accounts: https://docs.cdp.coinbase.com/server-wallets/v2/evm-features/smart-accounts
/// - Spend Permissions: https://docs.cdp.coinbase.com/server-wallets/v2/evm-features/spend-permissions
#[derive(Clone)]
pub struct CdpClient {
    http_client: reqwest::Client,
    sidecar_url: String,
    mock_mode: bool,
}

impl CdpClient {
    pub fn new(settings: &CdpSettings) -> Self {
        let sidecar_url = std::env::var("CDP_SIDECAR_URL")
            .unwrap_or_else(|_| "http://localhost:3001".to_string());
        
        let mock_mode = settings.api_key_name.is_empty();
        
        Self {
            http_client: reqwest::Client::new(),
            sidecar_url,
            mock_mode,
        }
    }

    /// Check if CDP is properly configured
    pub fn is_configured(&self) -> bool {
        !self.mock_mode
    }

    /// Check if the sidecar is available
    pub async fn health_check(&self) -> bool {
        if self.mock_mode {
            return true;
        }
        
        match self.http_client
            .get(format!("{}/health", self.sidecar_url))
            .timeout(std::time::Duration::from_secs(2))
            .send()
            .await
        {
            Ok(resp) => resp.status().is_success(),
            Err(_) => false,
        }
    }

    /// Get the USDC balance for a Smart Account
    pub async fn get_balance(&self, smart_account: &str, network: &str) -> AppResult<f64> {
        if self.mock_mode {
            tracing::debug!(smart_account = %smart_account, "Mock mode: returning mock balance");
            return Ok(100.0);
        }

        let response = self.http_client
            .get(format!("{}/balance/{}", self.sidecar_url, smart_account))
            .query(&[("network", network)])
            .send()
            .await
            .map_err(|e| AppError::PaymentFailed(format!("Failed to get balance: {}", e)))?;

        if !response.status().is_success() {
            let error = response.text().await.unwrap_or_default();
            return Err(AppError::PaymentFailed(format!("Balance check failed: {}", error)));
        }

        let data: BalanceResponse = response.json().await
            .map_err(|e| AppError::PaymentFailed(format!("Failed to parse balance: {}", e)))?;

        Ok(data.balance_usdc)
    }

    /// Execute a payment using the user's Spend Permission
    /// 
    /// This calls the sidecar which uses the CDP SDK to:
    /// 1. Verify the spend permission exists
    /// 2. Execute the transfer via the Spend Permission Manager contract
    /// 3. Return the transaction proof for x402
    pub async fn execute_payment(
        &self,
        smart_account: &str,
        to_wallet: &str,
        amount_raw: &str,
        network: &str,
    ) -> AppResult<PaymentResult> {
        // Always try to call the sidecar - it has its own mock mode
        tracing::info!(
            smart_account = %smart_account,
            to = %to_wallet,
            amount = %amount_raw,
            network = %network,
            "Executing payment via CDP Spend Permission"
        );

        let request = PayRequest {
            smart_account: smart_account.to_string(),
            to_wallet: to_wallet.to_string(),
            amount_raw: amount_raw.to_string(),
            network: network.to_string(),
        };

        let response = self.http_client
            .post(format!("{}/pay", self.sidecar_url))
            .json(&request)
            .send()
            .await
            .map_err(|e| AppError::PaymentFailed(format!("Payment request failed: {}", e)))?;

        if !response.status().is_success() {
            let error = response.text().await.unwrap_or_default();
            return Err(AppError::PaymentFailed(format!("Payment failed: {}", error)));
        }

        let data: PayResponse = response.json().await
            .map_err(|e| AppError::PaymentFailed(format!("Failed to parse payment response: {}", e)))?;

        Ok(PaymentResult {
            tx_hash: data.tx_hash,
            // Use the full payment_header which is base64-encoded x402 proof
            signature: data.payment_header.unwrap_or(data.signature),
            nonce: data.nonce,
        })
    }

    /// Check if a Smart Account has granted spend permission to the gateway
    pub async fn has_spend_permission(
        &self,
        smart_account: &str,
        amount_usd: f64,
    ) -> AppResult<bool> {
        if self.mock_mode {
            return Ok(true);
        }

        let response = self.http_client
            .get(format!("{}/permission/{}", self.sidecar_url, smart_account))
            .send()
            .await
            .map_err(|e| AppError::PaymentFailed(format!("Permission check failed: {}", e)))?;

        if !response.status().is_success() {
            return Ok(false);
        }

        let data: PermissionResponse = response.json().await
            .map_err(|e| AppError::PaymentFailed(format!("Failed to parse permission: {}", e)))?;

        Ok(data.has_permission && data.allowance_usdc >= amount_usd)
    }

    /// Get remaining spend allowance for a Smart Account
    pub async fn get_spend_allowance(&self, smart_account: &str) -> AppResult<f64> {
        if self.mock_mode {
            return Ok(1000.0);
        }

        let response = self.http_client
            .get(format!("{}/permission/{}", self.sidecar_url, smart_account))
            .send()
            .await
            .map_err(|e| AppError::PaymentFailed(format!("Allowance check failed: {}", e)))?;

        if !response.status().is_success() {
            return Ok(0.0);
        }

        let data: PermissionResponse = response.json().await
            .map_err(|e| AppError::PaymentFailed(format!("Failed to parse allowance: {}", e)))?;

        Ok(data.allowance_usdc)
    }
}

// Request/Response types for sidecar communication

#[derive(Debug, Serialize)]
struct PayRequest {
    smart_account: String,
    to_wallet: String,
    amount_raw: String,
    network: String,
}

#[derive(Debug, Deserialize)]
struct PayResponse {
    success: bool,
    tx_hash: String,
    signature: String,
    nonce: String,
    /// The base64-encoded X-PAYMENT header value (full x402 proof)
    payment_header: Option<String>,
}

#[derive(Debug, Deserialize)]
struct BalanceResponse {
    address: String,
    network: String,
    balance_usdc: f64,
    #[allow(dead_code)]
    balance_raw: String,
    #[allow(dead_code)]
    is_smart_account: Option<bool>,
}

#[derive(Debug, Deserialize)]
struct PermissionResponse {
    #[allow(dead_code)]
    smart_account: String,
    has_permission: bool,
    allowance_usdc: f64,
    #[allow(dead_code)]
    allowance_raw: String,
}

/// Result of a successful payment execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentResult {
    /// Transaction hash on-chain
    pub tx_hash: String,
    /// Base64-encoded x402 payment proof for the X-PAYMENT header
    pub signature: String,
    /// Nonce used for the transaction
    pub nonce: String,
}
