use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use serde::{Deserialize, Serialize};

use crate::error::{AppError, AppResult};

/// Payment requirements parsed from a 402 response
#[derive(Debug, Clone)]
pub struct PaymentRequired {
    pub amount_usd: f64,
    pub amount_raw: String,
    pub currency: String,
    pub recipient: String,
    pub network: String,
    /// The original payload for constructing payment
    pub payload: PaymentPayload,
}

/// The x402 payment payload structure
/// Based on https://github.com/coinbase/x402
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentPayload {
    /// Payment scheme version
    #[serde(default)]
    pub scheme: String,
    /// Network identifier (e.g., "base", "base-sepolia")
    pub network: String,
    /// Payment recipient address
    pub pay_to: String,
    /// Amount in smallest unit (e.g., 6 decimals for USDC)
    pub max_amount_required: String,
    /// Token address (USDC contract)
    #[serde(default)]
    pub asset: String,
    /// Additional data for the payment
    #[serde(default)]
    pub extra: Option<serde_json::Value>,
}

/// Proof of payment to attach to retry request
#[derive(Debug, Clone)]
pub struct PaymentProof {
    pub tx_hash: String,
    pub proof_header: String, // Value for X-PAYMENT header
}

/// Parse the X-PAYMENT-REQUIRED header from a 402 response
pub fn parse_payment_required(headers: &reqwest::header::HeaderMap) -> AppResult<PaymentRequired> {
    let header_value = headers
        .get("X-PAYMENT-REQUIRED")
        .or_else(|| headers.get("x-payment-required"))
        .ok_or(AppError::MissingPaymentHeader)?;

    let header_str = header_value
        .to_str()
        .map_err(|_| AppError::InvalidPaymentHeader)?;

    // The header can be either:
    // 1. Base64-encoded JSON
    // 2. Direct JSON
    // Try base64 first, then direct JSON
    let payload: PaymentPayload = if let Ok(decoded) = BASE64.decode(header_str) {
        serde_json::from_slice(&decoded).map_err(|e| {
            tracing::error!("Failed to parse base64 payment header: {}", e);
            AppError::InvalidPaymentHeader
        })?
    } else {
        serde_json::from_str(header_str).map_err(|e| {
            tracing::error!("Failed to parse payment header JSON: {}", e);
            AppError::InvalidPaymentHeader
        })?
    };

    let amount_usd = parse_amount_to_usd(&payload.max_amount_required, &payload.asset);

    Ok(PaymentRequired {
        amount_usd,
        amount_raw: payload.max_amount_required.clone(),
        currency: detect_currency(&payload.asset),
        recipient: payload.pay_to.clone(),
        network: payload.network.clone(),
        payload,
    })
}

/// Parse raw amount to USD value based on currency
fn parse_amount_to_usd(amount: &str, asset: &str) -> f64 {
    // USDC has 6 decimals: "50000" = $0.05
    // Detect if this is USDC by asset address or currency hint
    let is_usdc = asset.is_empty()
        || asset.to_lowercase().contains("usdc")
        || is_known_usdc_address(asset);

    if is_usdc {
        let raw: u64 = amount.parse().unwrap_or(0);
        raw as f64 / 1_000_000.0
    } else {
        // For other tokens, we'd need price feeds
        // For now, assume USDC
        let raw: u64 = amount.parse().unwrap_or(0);
        raw as f64 / 1_000_000.0
    }
}

/// Detect currency from asset address
fn detect_currency(asset: &str) -> String {
    if asset.is_empty() || is_known_usdc_address(asset) {
        "USDC".to_string()
    } else {
        "UNKNOWN".to_string()
    }
}

/// Check if address is a known USDC contract
fn is_known_usdc_address(address: &str) -> bool {
    let known_usdc = [
        // Base Mainnet USDC
        "0x833589fcd6edb6e08f4c7c32d4f71b54bda02913",
        // Base Sepolia USDC
        "0x036cbd53842c5426634e7929541ec2318f3dcf7e",
        // Ethereum Mainnet USDC
        "0xa0b86991c6218b36c1d19d4a2e9eb0ce3606eb48",
    ];

    let lower = address.to_lowercase();
    known_usdc.iter().any(|&addr| lower == addr)
}

/// Build the X-PAYMENT header value for the retry request
/// This is the proof that payment was made
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentHeader {
    /// The scheme used (e.g., "exact-evm")
    pub scheme: String,
    /// Network where payment was made
    pub network: String,
    /// Signed authorization payload
    pub payload: PaymentAuthorizationPayload,
    /// Signature of the payload
    pub signature: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PaymentAuthorizationPayload {
    /// Version string
    pub version: String,
    /// Sender (payer) address
    pub from: String,
    /// Recipient address
    pub to: String,
    /// Payment amount
    pub value: String,
    /// Valid after timestamp
    pub valid_after: u64,
    /// Valid before timestamp
    pub valid_before: u64,
    /// Unique nonce
    pub nonce: String,
}

/// Encode a payment header for the X-PAYMENT header
pub fn encode_payment_header(header: &PaymentHeader) -> AppResult<String> {
    let json = serde_json::to_string(header)?;
    Ok(BASE64.encode(json.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_amount_to_usd() {
        assert!((parse_amount_to_usd("50000", "") - 0.05).abs() < 0.0001);
        assert!((parse_amount_to_usd("1000000", "") - 1.0).abs() < 0.0001);
        assert!((parse_amount_to_usd("100000000", "") - 100.0).abs() < 0.0001);
    }

    #[test]
    fn test_is_known_usdc() {
        assert!(is_known_usdc_address(
            "0x833589fcd6edb6e08f4c7c32d4f71b54bda02913"
        ));
        assert!(is_known_usdc_address(
            "0x833589FCD6eDb6E08f4c7C32D4f71b54BDA02913"
        )); // case insensitive
        assert!(!is_known_usdc_address("0x1234567890abcdef"));
    }
}
