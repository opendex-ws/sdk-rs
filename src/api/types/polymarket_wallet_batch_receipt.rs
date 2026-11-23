pub use crate::prelude::*;

/// Receipt for a deposit wallet transaction batch. The batch runs after the
/// response; watch `GET /wallet` or the funding status push for the result.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PolymarketWalletBatchReceipt {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deposit_wallet: Option<String>,
    /// Error code when the batch failed.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// When a rate-limited request can be sent again (ISO 8601).
    #[serde(rename = "nextRetryAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_retry_at: Option<String>,
    /// Operation name, for example `withdraw` or `redeemPositions`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub op: Option<String>,
    /// `pending` after submission; `submission_unknown` while the relayer result is not known; `failed` on error.
    pub state: String,
    /// Relayer transaction ID, once known.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_id: Option<String>,
}

impl PolymarketWalletBatchReceipt {
    pub fn builder() -> PolymarketWalletBatchReceiptBuilder {
        <PolymarketWalletBatchReceiptBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PolymarketWalletBatchReceiptBuilder {
    deposit_wallet: Option<String>,
    error: Option<String>,
    next_retry_at: Option<String>,
    op: Option<String>,
    state: Option<String>,
    transaction_id: Option<String>,
}

impl PolymarketWalletBatchReceiptBuilder {
    pub fn deposit_wallet(mut self, value: impl Into<String>) -> Self {
        self.deposit_wallet = Some(value.into());
        self
    }

    pub fn error(mut self, value: impl Into<String>) -> Self {
        self.error = Some(value.into());
        self
    }

    pub fn next_retry_at(mut self, value: impl Into<String>) -> Self {
        self.next_retry_at = Some(value.into());
        self
    }

    pub fn op(mut self, value: impl Into<String>) -> Self {
        self.op = Some(value.into());
        self
    }

    pub fn state(mut self, value: impl Into<String>) -> Self {
        self.state = Some(value.into());
        self
    }

    pub fn transaction_id(mut self, value: impl Into<String>) -> Self {
        self.transaction_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PolymarketWalletBatchReceipt`].
    /// This method will fail if any of the following fields are not set:
    /// - [`state`](PolymarketWalletBatchReceiptBuilder::state)
    pub fn build(self) -> Result<PolymarketWalletBatchReceipt, BuildError> {
        Ok(PolymarketWalletBatchReceipt {
            deposit_wallet: self.deposit_wallet,
            error: self.error,
            next_retry_at: self.next_retry_at,
            op: self.op,
            state: self
                .state
                .ok_or_else(|| BuildError::missing_field("state"))?,
            transaction_id: self.transaction_id,
        })
    }
}
