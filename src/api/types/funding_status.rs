pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct FundingStatus {
    /// Public venue account: the Polymarket Beacon or HyperCore account.
    #[serde(rename = "accountAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_address: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub balance: Option<BalanceSummary>,
    #[serde(rename = "balanceAvailable")]
    pub balance_available: bool,
    /// New funding is blocked while identity or the destination needs recovery.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocked: Option<bool>,
    #[serde(rename = "depositWallet")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deposit_wallet: Option<String>,
    pub enabled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(rename = "hyperliquidWithdrawals")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hyperliquid_withdrawals: Option<Vec<Operation>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identity: Option<FundingIdentity>,
    #[serde(rename = "legacyWallet")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub legacy_wallet: Option<String>,
    #[serde(rename = "nextRetryAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_retry_at: Option<String>,
    #[serde(rename = "operationId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operation_id: Option<String>,
    pub operations: Vec<FundingOperation>,
    #[serde(rename = "pendingWithdrawalOperationId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pending_withdrawal_operation_id: Option<String>,
    pub phase: String,
    #[serde(rename = "setupReady")]
    pub setup_ready: bool,
    pub state: String,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
    pub venue: String,
    pub version: i64,
    /// New Hyperliquid withdrawals are blocked while one is unresolved.
    #[serde(rename = "withdrawalBlocked")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub withdrawal_blocked: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub withdrawals: Option<Vec<WithdrawalOperation>>,
}

impl FundingStatus {
    pub fn builder() -> FundingStatusBuilder {
        <FundingStatusBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FundingStatusBuilder {
    account_address: Option<String>,
    balance: Option<BalanceSummary>,
    balance_available: Option<bool>,
    blocked: Option<bool>,
    deposit_wallet: Option<String>,
    enabled: Option<bool>,
    error: Option<String>,
    hyperliquid_withdrawals: Option<Vec<Operation>>,
    identity: Option<FundingIdentity>,
    legacy_wallet: Option<String>,
    next_retry_at: Option<String>,
    operation_id: Option<String>,
    operations: Option<Vec<FundingOperation>>,
    pending_withdrawal_operation_id: Option<String>,
    phase: Option<String>,
    setup_ready: Option<bool>,
    state: Option<String>,
    updated_at: Option<String>,
    venue: Option<String>,
    version: Option<i64>,
    withdrawal_blocked: Option<bool>,
    withdrawals: Option<Vec<WithdrawalOperation>>,
}

impl FundingStatusBuilder {
    pub fn account_address(mut self, value: impl Into<String>) -> Self {
        self.account_address = Some(value.into());
        self
    }

    pub fn balance(mut self, value: BalanceSummary) -> Self {
        self.balance = Some(value);
        self
    }

    pub fn balance_available(mut self, value: bool) -> Self {
        self.balance_available = Some(value);
        self
    }

    pub fn blocked(mut self, value: bool) -> Self {
        self.blocked = Some(value);
        self
    }

    pub fn deposit_wallet(mut self, value: impl Into<String>) -> Self {
        self.deposit_wallet = Some(value.into());
        self
    }

    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }

    pub fn error(mut self, value: impl Into<String>) -> Self {
        self.error = Some(value.into());
        self
    }

    pub fn hyperliquid_withdrawals(mut self, value: Vec<Operation>) -> Self {
        self.hyperliquid_withdrawals = Some(value);
        self
    }

    pub fn identity(mut self, value: FundingIdentity) -> Self {
        self.identity = Some(value);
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

    pub fn operation_id(mut self, value: impl Into<String>) -> Self {
        self.operation_id = Some(value.into());
        self
    }

    pub fn operations(mut self, value: Vec<FundingOperation>) -> Self {
        self.operations = Some(value);
        self
    }

    pub fn pending_withdrawal_operation_id(mut self, value: impl Into<String>) -> Self {
        self.pending_withdrawal_operation_id = Some(value.into());
        self
    }

    pub fn phase(mut self, value: impl Into<String>) -> Self {
        self.phase = Some(value.into());
        self
    }

    pub fn setup_ready(mut self, value: bool) -> Self {
        self.setup_ready = Some(value);
        self
    }

    pub fn state(mut self, value: impl Into<String>) -> Self {
        self.state = Some(value.into());
        self
    }

    pub fn updated_at(mut self, value: impl Into<String>) -> Self {
        self.updated_at = Some(value.into());
        self
    }

    pub fn venue(mut self, value: impl Into<String>) -> Self {
        self.venue = Some(value.into());
        self
    }

    pub fn version(mut self, value: i64) -> Self {
        self.version = Some(value);
        self
    }

    pub fn withdrawal_blocked(mut self, value: bool) -> Self {
        self.withdrawal_blocked = Some(value);
        self
    }

    pub fn withdrawals(mut self, value: Vec<WithdrawalOperation>) -> Self {
        self.withdrawals = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`FundingStatus`].
    /// This method will fail if any of the following fields are not set:
    /// - [`balance_available`](FundingStatusBuilder::balance_available)
    /// - [`enabled`](FundingStatusBuilder::enabled)
    /// - [`operations`](FundingStatusBuilder::operations)
    /// - [`phase`](FundingStatusBuilder::phase)
    /// - [`setup_ready`](FundingStatusBuilder::setup_ready)
    /// - [`state`](FundingStatusBuilder::state)
    /// - [`updated_at`](FundingStatusBuilder::updated_at)
    /// - [`venue`](FundingStatusBuilder::venue)
    /// - [`version`](FundingStatusBuilder::version)
    pub fn build(self) -> Result<FundingStatus, BuildError> {
        Ok(FundingStatus {
            account_address: self.account_address,
            balance: self.balance,
            balance_available: self
                .balance_available
                .ok_or_else(|| BuildError::missing_field("balance_available"))?,
            blocked: self.blocked,
            deposit_wallet: self.deposit_wallet,
            enabled: self
                .enabled
                .ok_or_else(|| BuildError::missing_field("enabled"))?,
            error: self.error,
            hyperliquid_withdrawals: self.hyperliquid_withdrawals,
            identity: self.identity,
            legacy_wallet: self.legacy_wallet,
            next_retry_at: self.next_retry_at,
            operation_id: self.operation_id,
            operations: self
                .operations
                .ok_or_else(|| BuildError::missing_field("operations"))?,
            pending_withdrawal_operation_id: self.pending_withdrawal_operation_id,
            phase: self
                .phase
                .ok_or_else(|| BuildError::missing_field("phase"))?,
            setup_ready: self
                .setup_ready
                .ok_or_else(|| BuildError::missing_field("setup_ready"))?,
            state: self
                .state
                .ok_or_else(|| BuildError::missing_field("state"))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| BuildError::missing_field("updated_at"))?,
            venue: self
                .venue
                .ok_or_else(|| BuildError::missing_field("venue"))?,
            version: self
                .version
                .ok_or_else(|| BuildError::missing_field("version"))?,
            withdrawal_blocked: self.withdrawal_blocked,
            withdrawals: self.withdrawals,
        })
    }
}
