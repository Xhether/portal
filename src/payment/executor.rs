use crate::error::{AppError, AppResult};
use crate::payment::cdp_client::CdpClient;
use crate::proxy::x402::{PaymentProof, PaymentRequired};

/// Payment executor service
/// 
/// Handles the actual execution of x402 payments using CDP via the sidecar.
/// 
/// The x402 protocol uses EIP-3009 (transferWithAuthorization) for USDC,
/// which allows gasless payments where only a signature is needed.
pub struct PaymentExecutor {
    cdp_client: CdpClient,
}

impl PaymentExecutor {
    pub fn new(cdp_client: CdpClient) -> Self {
        Self { cdp_client }
    }

    /// Execute a payment for an x402 request
    /// 
    /// This:
    /// 1. Checks if the user has sufficient balance
    /// 2. Checks if spend permission is granted
    /// 3. Calls the CDP sidecar to create the EIP-3009 signature
    /// 4. Returns the payment proof for the X-PAYMENT header
    pub async fn execute(
        &self,
        wallet_address: &str,
        payment_req: &PaymentRequired,
    ) -> AppResult<PaymentProof> {
        tracing::info!(
            wallet = %wallet_address,
            recipient = %payment_req.recipient,
            amount_usd = %payment_req.amount_usd,
            network = %payment_req.network,
            "Executing x402 payment"
        );

        // Check balance
        let balance = self
            .cdp_client
            .get_balance(wallet_address, &payment_req.network)
            .await?;

        if balance < payment_req.amount_usd {
            tracing::warn!(
                wallet = %wallet_address,
                balance = %balance,
                required = %payment_req.amount_usd,
                "Insufficient balance"
            );
            return Err(AppError::InsufficientBalance);
        }

        // Check spend permission
        let has_permission = self
            .cdp_client
            .has_spend_permission(wallet_address, payment_req.amount_usd)
            .await?;

        if !has_permission {
            return Err(AppError::PaymentFailed(
                "Spend permission not granted or insufficient allowance".into(),
            ));
        }

        // Execute the payment via CDP sidecar
        // The sidecar handles EIP-3009 signature generation
        let result = self
            .cdp_client
            .execute_payment(
                wallet_address,
                &payment_req.recipient,
                &payment_req.amount_raw,
                &payment_req.network,
            )
            .await?;

        tracing::info!(
            wallet = %wallet_address,
            tx_hash = %result.tx_hash,
            "Payment executed successfully"
        );

        Ok(PaymentProof {
            tx_hash: result.tx_hash,
            proof_header: result.signature, // The sidecar returns the full encoded payment header
        })
    }

    /// Get the CDP client for direct access
    pub fn cdp_client(&self) -> &CdpClient {
        &self.cdp_client
    }
}
