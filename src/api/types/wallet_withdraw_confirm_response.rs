pub use crate::prelude::*;

/// Result of submitting a signed wallet withdrawal, including the transaction signature and its confirmation state at response time.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct WalletWithdrawConfirmResponse {
    /// Network transaction identifier for the broadcast withdrawal. Its presence does not mean the transaction confirmed.
    pub signature: String,
    /// `confirmed` means the transaction was seen on chain; `pending` means it was broadcast but the outcome is still unknown.
    pub status: WalletWithdrawConfirmStatus,
}

impl WalletWithdrawConfirmResponse {
    pub fn builder() -> WalletWithdrawConfirmResponseBuilder {
        <WalletWithdrawConfirmResponseBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WalletWithdrawConfirmResponseBuilder {
    signature: Option<String>,
    status: Option<WalletWithdrawConfirmStatus>,
}

impl WalletWithdrawConfirmResponseBuilder {
    pub fn signature(mut self, value: impl Into<String>) -> Self {
        self.signature = Some(value.into());
        self
    }

    pub fn status(mut self, value: WalletWithdrawConfirmStatus) -> Self {
        self.status = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`WalletWithdrawConfirmResponse`].
    /// This method will fail if any of the following fields are not set:
    /// - [`signature`](WalletWithdrawConfirmResponseBuilder::signature)
    /// - [`status`](WalletWithdrawConfirmResponseBuilder::status)
    pub fn build(self) -> Result<WalletWithdrawConfirmResponse, BuildError> {
        Ok(WalletWithdrawConfirmResponse {
            signature: self
                .signature
                .ok_or_else(|| BuildError::missing_field("signature"))?,
            status: self
                .status
                .ok_or_else(|| BuildError::missing_field("status"))?,
        })
    }
}
