pub use crate::prelude::*;

/// Combined affiliate SOL and USDC balances for the managed wallet.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct AffiliateWithdrawalSummaryResponse {
    #[serde(rename = "availableLamports")]
    pub available_lamports: i64,
    /// Per-chain balances. The first entry is SOL.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chains: Option<Vec<AffiliateChainWithdrawalSummary>>,
    #[serde(rename = "explorerUrl")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub explorer_url: Option<String>,
    #[serde(rename = "hasEnoughSol")]
    pub has_enough_sol: bool,
    /// Idempotency key of the active managed request, when one exists.
    #[serde(rename = "pendingIdempotencyKey")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pending_idempotency_key: Option<String>,
    /// Canonical managed Solana wallet address.
    pub recipient: String,
    #[serde(rename = "requiredLamports")]
    pub required_lamports: i64,
    pub sol: AffiliateFeeAssetBalance,
    /// AVAILABLE, EMPTY, PENDING, SUBMITTED, LEGACY_WITHDRAWAL_PENDING, or INSUFFICIENT_SOL.
    pub status: String,
    #[serde(rename = "transactionSignature")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_signature: Option<String>,
    pub usdc: AffiliateFeeAssetBalance,
}

impl AffiliateWithdrawalSummaryResponse {
    pub fn builder() -> AffiliateWithdrawalSummaryResponseBuilder {
        <AffiliateWithdrawalSummaryResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct AffiliateWithdrawalSummaryResponseBuilder {
    available_lamports: Option<i64>,
    chains: Option<Vec<AffiliateChainWithdrawalSummary>>,
    explorer_url: Option<String>,
    has_enough_sol: Option<bool>,
    pending_idempotency_key: Option<String>,
    recipient: Option<String>,
    required_lamports: Option<i64>,
    sol: Option<AffiliateFeeAssetBalance>,
    status: Option<String>,
    transaction_signature: Option<String>,
    usdc: Option<AffiliateFeeAssetBalance>,
}

impl AffiliateWithdrawalSummaryResponseBuilder {
    pub fn available_lamports(mut self, value: i64) -> Self {
        self.available_lamports = Some(value);
        self
    }

    pub fn chains(mut self, value: Vec<AffiliateChainWithdrawalSummary>) -> Self {
        self.chains = Some(value);
        self
    }

    pub fn explorer_url(mut self, value: impl Into<String>) -> Self {
        self.explorer_url = Some(value.into());
        self
    }

    pub fn has_enough_sol(mut self, value: bool) -> Self {
        self.has_enough_sol = Some(value);
        self
    }

    pub fn pending_idempotency_key(mut self, value: impl Into<String>) -> Self {
        self.pending_idempotency_key = Some(value.into());
        self
    }

    pub fn recipient(mut self, value: impl Into<String>) -> Self {
        self.recipient = Some(value.into());
        self
    }

    pub fn required_lamports(mut self, value: i64) -> Self {
        self.required_lamports = Some(value);
        self
    }

    pub fn sol(mut self, value: AffiliateFeeAssetBalance) -> Self {
        self.sol = Some(value);
        self
    }

    pub fn status(mut self, value: impl Into<String>) -> Self {
        self.status = Some(value.into());
        self
    }

    pub fn transaction_signature(mut self, value: impl Into<String>) -> Self {
        self.transaction_signature = Some(value.into());
        self
    }

    pub fn usdc(mut self, value: AffiliateFeeAssetBalance) -> Self {
        self.usdc = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`AffiliateWithdrawalSummaryResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`available_lamports`](AffiliateWithdrawalSummaryResponseBuilder::available_lamports)
    /// - [`has_enough_sol`](AffiliateWithdrawalSummaryResponseBuilder::has_enough_sol)
    /// - [`recipient`](AffiliateWithdrawalSummaryResponseBuilder::recipient)
    /// - [`required_lamports`](AffiliateWithdrawalSummaryResponseBuilder::required_lamports)
    /// - [`sol`](AffiliateWithdrawalSummaryResponseBuilder::sol)
    /// - [`status`](AffiliateWithdrawalSummaryResponseBuilder::status)
    /// - [`usdc`](AffiliateWithdrawalSummaryResponseBuilder::usdc)
    pub fn build(self) -> Result<AffiliateWithdrawalSummaryResponse, BuildError> {
        Ok(AffiliateWithdrawalSummaryResponse {
            available_lamports: self
                .available_lamports
                .ok_or_else(|| BuildError::missing_field("available_lamports"))?,
            chains: self.chains,
            explorer_url: self.explorer_url,
            has_enough_sol: self
                .has_enough_sol
                .ok_or_else(|| BuildError::missing_field("has_enough_sol"))?,
            pending_idempotency_key: self.pending_idempotency_key,
            recipient: self
                .recipient
                .ok_or_else(|| BuildError::missing_field("recipient"))?,
            required_lamports: self
                .required_lamports
                .ok_or_else(|| BuildError::missing_field("required_lamports"))?,
            sol: self.sol.ok_or_else(|| BuildError::missing_field("sol"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
            transaction_signature: self.transaction_signature,
            usdc: self.usdc.ok_or_else(|| BuildError::missing_field("usdc"))?,
        })
    }
}
