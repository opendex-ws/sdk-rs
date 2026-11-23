pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct HyperliquidWithdrawalOperation {
    #[serde(rename = "amountAtomic")]
    pub amount_atomic: String,
    #[serde(rename = "arbitrumTransaction")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub arbitrum_transaction: Option<String>,
    #[serde(rename = "bridgeRequestId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bridge_request_id: Option<String>,
    #[serde(rename = "bridgeTransaction")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bridge_transaction: Option<String>,
    #[serde(rename = "createdAt")]
    pub created_at: String,
    #[serde(rename = "destinationAddress")]
    pub destination_address: String,
    #[serde(rename = "expectedCreditAtomic")]
    pub expected_credit_atomic: String,
    #[serde(rename = "expiresAt")]
    pub expires_at: String,
    pub fees: Vec<Fee>,
    #[serde(rename = "hyperliquidNonce")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hyperliquid_nonce: Option<String>,
    #[serde(rename = "hyperliquidTransaction")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hyperliquid_transaction: Option<String>,
    pub kind: String,
    #[serde(rename = "minimumCreditAtomic")]
    pub minimum_credit_atomic: String,
    #[serde(rename = "operationId")]
    pub operation_id: String,
    pub phase: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    pub recipient: String,
    #[serde(rename = "refundTransaction")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub refund_transaction: Option<String>,
    #[serde(rename = "solanaTransaction")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub solana_transaction: Option<String>,
    pub state: String,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
    pub venue: String,
    pub version: i64,
}

impl HyperliquidWithdrawalOperation {
    pub fn builder() -> HyperliquidWithdrawalOperationBuilder {
        <HyperliquidWithdrawalOperationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct HyperliquidWithdrawalOperationBuilder {
    amount_atomic: Option<String>,
    arbitrum_transaction: Option<String>,
    bridge_request_id: Option<String>,
    bridge_transaction: Option<String>,
    created_at: Option<String>,
    destination_address: Option<String>,
    expected_credit_atomic: Option<String>,
    expires_at: Option<String>,
    fees: Option<Vec<Fee>>,
    hyperliquid_nonce: Option<String>,
    hyperliquid_transaction: Option<String>,
    kind: Option<String>,
    minimum_credit_atomic: Option<String>,
    operation_id: Option<String>,
    phase: Option<String>,
    reason: Option<String>,
    recipient: Option<String>,
    refund_transaction: Option<String>,
    solana_transaction: Option<String>,
    state: Option<String>,
    updated_at: Option<String>,
    venue: Option<String>,
    version: Option<i64>,
}

impl HyperliquidWithdrawalOperationBuilder {
    pub fn amount_atomic(mut self, value: impl Into<String>) -> Self {
        self.amount_atomic = Some(value.into());
        self
    }

    pub fn arbitrum_transaction(mut self, value: impl Into<String>) -> Self {
        self.arbitrum_transaction = Some(value.into());
        self
    }

    pub fn bridge_request_id(mut self, value: impl Into<String>) -> Self {
        self.bridge_request_id = Some(value.into());
        self
    }

    pub fn bridge_transaction(mut self, value: impl Into<String>) -> Self {
        self.bridge_transaction = Some(value.into());
        self
    }

    pub fn created_at(mut self, value: impl Into<String>) -> Self {
        self.created_at = Some(value.into());
        self
    }

    pub fn destination_address(mut self, value: impl Into<String>) -> Self {
        self.destination_address = Some(value.into());
        self
    }

    pub fn expected_credit_atomic(mut self, value: impl Into<String>) -> Self {
        self.expected_credit_atomic = Some(value.into());
        self
    }

    pub fn expires_at(mut self, value: impl Into<String>) -> Self {
        self.expires_at = Some(value.into());
        self
    }

    pub fn fees(mut self, value: Vec<Fee>) -> Self {
        self.fees = Some(value);
        self
    }

    pub fn hyperliquid_nonce(mut self, value: impl Into<String>) -> Self {
        self.hyperliquid_nonce = Some(value.into());
        self
    }

    pub fn hyperliquid_transaction(mut self, value: impl Into<String>) -> Self {
        self.hyperliquid_transaction = Some(value.into());
        self
    }

    pub fn kind(mut self, value: impl Into<String>) -> Self {
        self.kind = Some(value.into());
        self
    }

    pub fn minimum_credit_atomic(mut self, value: impl Into<String>) -> Self {
        self.minimum_credit_atomic = Some(value.into());
        self
    }

    pub fn operation_id(mut self, value: impl Into<String>) -> Self {
        self.operation_id = Some(value.into());
        self
    }

    pub fn phase(mut self, value: impl Into<String>) -> Self {
        self.phase = Some(value.into());
        self
    }

    pub fn reason(mut self, value: impl Into<String>) -> Self {
        self.reason = Some(value.into());
        self
    }

    pub fn recipient(mut self, value: impl Into<String>) -> Self {
        self.recipient = Some(value.into());
        self
    }

    pub fn refund_transaction(mut self, value: impl Into<String>) -> Self {
        self.refund_transaction = Some(value.into());
        self
    }

    pub fn solana_transaction(mut self, value: impl Into<String>) -> Self {
        self.solana_transaction = Some(value.into());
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

    /// Consumes the builder and constructs a [`HyperliquidWithdrawalOperation`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount_atomic`](HyperliquidWithdrawalOperationBuilder::amount_atomic)
    /// - [`created_at`](HyperliquidWithdrawalOperationBuilder::created_at)
    /// - [`destination_address`](HyperliquidWithdrawalOperationBuilder::destination_address)
    /// - [`expected_credit_atomic`](HyperliquidWithdrawalOperationBuilder::expected_credit_atomic)
    /// - [`expires_at`](HyperliquidWithdrawalOperationBuilder::expires_at)
    /// - [`fees`](HyperliquidWithdrawalOperationBuilder::fees)
    /// - [`kind`](HyperliquidWithdrawalOperationBuilder::kind)
    /// - [`minimum_credit_atomic`](HyperliquidWithdrawalOperationBuilder::minimum_credit_atomic)
    /// - [`operation_id`](HyperliquidWithdrawalOperationBuilder::operation_id)
    /// - [`phase`](HyperliquidWithdrawalOperationBuilder::phase)
    /// - [`recipient`](HyperliquidWithdrawalOperationBuilder::recipient)
    /// - [`state`](HyperliquidWithdrawalOperationBuilder::state)
    /// - [`updated_at`](HyperliquidWithdrawalOperationBuilder::updated_at)
    /// - [`venue`](HyperliquidWithdrawalOperationBuilder::venue)
    /// - [`version`](HyperliquidWithdrawalOperationBuilder::version)
    pub fn build(self) -> Result<HyperliquidWithdrawalOperation, BuildError> {
        Ok(HyperliquidWithdrawalOperation {
            amount_atomic: self
                .amount_atomic
                .ok_or_else(|| BuildError::missing_field("amount_atomic"))?,
            arbitrum_transaction: self.arbitrum_transaction,
            bridge_request_id: self.bridge_request_id,
            bridge_transaction: self.bridge_transaction,
            created_at: self
                .created_at
                .ok_or_else(|| BuildError::missing_field("created_at"))?,
            destination_address: self
                .destination_address
                .ok_or_else(|| BuildError::missing_field("destination_address"))?,
            expected_credit_atomic: self
                .expected_credit_atomic
                .ok_or_else(|| BuildError::missing_field("expected_credit_atomic"))?,
            expires_at: self
                .expires_at
                .ok_or_else(|| BuildError::missing_field("expires_at"))?,
            fees: self.fees.ok_or_else(|| BuildError::missing_field("fees"))?,
            hyperliquid_nonce: self.hyperliquid_nonce,
            hyperliquid_transaction: self.hyperliquid_transaction,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            minimum_credit_atomic: self
                .minimum_credit_atomic
                .ok_or_else(|| BuildError::missing_field("minimum_credit_atomic"))?,
            operation_id: self
                .operation_id
                .ok_or_else(|| BuildError::missing_field("operation_id"))?,
            phase: self
                .phase
                .ok_or_else(|| BuildError::missing_field("phase"))?,
            reason: self.reason,
            recipient: self
                .recipient
                .ok_or_else(|| BuildError::missing_field("recipient"))?,
            refund_transaction: self.refund_transaction,
            solana_transaction: self.solana_transaction,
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
        })
    }
}
