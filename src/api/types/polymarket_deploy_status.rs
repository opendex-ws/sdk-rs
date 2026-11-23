pub use crate::prelude::*;

/// Deposit wallet deployment state from the signer.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PolymarketDeployStatus {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocked: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deployed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deposit_wallet: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub failed: Option<bool>,
    #[serde(rename = "legacyWallet")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub legacy_wallet: Option<String>,
    #[serde(rename = "nextRetryAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_retry_at: Option<String>,
    /// Parent account that owns the deposit wallet.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    /// Same values as `PolymarketActivationState`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub phase: Option<String>,
    /// A failed deployment can be retried.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retryable: Option<bool>,
    /// Relayer transaction ID of the deployment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub transaction_id: Option<String>,
}

impl PolymarketDeployStatus {
    pub fn builder() -> PolymarketDeployStatusBuilder {
        <PolymarketDeployStatusBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PolymarketDeployStatusBuilder {
    blocked: Option<bool>,
    deployed: Option<bool>,
    deposit_wallet: Option<String>,
    error: Option<String>,
    failed: Option<bool>,
    legacy_wallet: Option<String>,
    next_retry_at: Option<String>,
    owner: Option<String>,
    phase: Option<String>,
    retryable: Option<bool>,
    transaction_id: Option<String>,
}

impl PolymarketDeployStatusBuilder {
    pub fn blocked(mut self, value: bool) -> Self {
        self.blocked = Some(value);
        self
    }

    pub fn deployed(mut self, value: bool) -> Self {
        self.deployed = Some(value);
        self
    }

    pub fn deposit_wallet(mut self, value: impl Into<String>) -> Self {
        self.deposit_wallet = Some(value.into());
        self
    }

    pub fn error(mut self, value: impl Into<String>) -> Self {
        self.error = Some(value.into());
        self
    }

    pub fn failed(mut self, value: bool) -> Self {
        self.failed = Some(value);
        self
    }

    pub fn legacy_wallet(mut self, value: impl Into<String>) -> Self {
        self.legacy_wallet = Some(value.into());
        self
    }

    pub fn next_retry_at(mut self, value: impl Into<String>) -> Self {
        self.next_retry_at = Some(value.into());
        self
    }

    pub fn owner(mut self, value: impl Into<String>) -> Self {
        self.owner = Some(value.into());
        self
    }

    pub fn phase(mut self, value: impl Into<String>) -> Self {
        self.phase = Some(value.into());
        self
    }

    pub fn retryable(mut self, value: bool) -> Self {
        self.retryable = Some(value);
        self
    }

    pub fn transaction_id(mut self, value: impl Into<String>) -> Self {
        self.transaction_id = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PolymarketDeployStatus`].
    pub fn build(self) -> Result<PolymarketDeployStatus, BuildError> {
        Ok(PolymarketDeployStatus {
            blocked: self.blocked,
            deployed: self.deployed,
            deposit_wallet: self.deposit_wallet,
            error: self.error,
            failed: self.failed,
            legacy_wallet: self.legacy_wallet,
            next_retry_at: self.next_retry_at,
            owner: self.owner,
            phase: self.phase,
            retryable: self.retryable,
            transaction_id: self.transaction_id,
        })
    }
}
