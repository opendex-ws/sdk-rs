pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct WithdrawalOperation {
    #[serde(rename = "destinationChainId")]
    pub destination_chain_id: i64,
    #[serde(rename = "destinationCurrency")]
    pub destination_currency: String,
    #[serde(rename = "destinationDecimals")]
    pub destination_decimals: i64,
    #[serde(rename = "destinationSymbol")]
    pub destination_symbol: String,
    #[serde(rename = "destinationTransaction")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub destination_transaction: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(rename = "expectedCreditAtomic")]
    pub expected_credit_atomic: String,
    #[serde(rename = "expiresAt")]
    pub expires_at: String,
    #[serde(rename = "feeAtomic")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fee_atomic: Option<String>,
    #[serde(rename = "feeUsd")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fee_usd: Option<String>,
    pub kind: String,
    #[serde(rename = "minimumCreditAtomic")]
    pub minimum_credit_atomic: String,
    #[serde(rename = "nextRetryAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_retry_at: Option<String>,
    #[serde(rename = "operationId")]
    pub operation_id: String,
    #[serde(rename = "ownerApproval")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner_approval: Option<OwnerApproval>,
    pub phase: String,
    pub recipient: String,
    #[serde(rename = "sourceAmountAtomic")]
    pub source_amount_atomic: String,
    #[serde(rename = "sourceTransaction")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_transaction: Option<String>,
    pub state: String,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
    pub venue: String,
    pub version: i64,
}

impl WithdrawalOperation {
    pub fn builder() -> WithdrawalOperationBuilder {
        <WithdrawalOperationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WithdrawalOperationBuilder {
    destination_chain_id: Option<i64>,
    destination_currency: Option<String>,
    destination_decimals: Option<i64>,
    destination_symbol: Option<String>,
    destination_transaction: Option<String>,
    error: Option<String>,
    expected_credit_atomic: Option<String>,
    expires_at: Option<String>,
    fee_atomic: Option<String>,
    fee_usd: Option<String>,
    kind: Option<String>,
    minimum_credit_atomic: Option<String>,
    next_retry_at: Option<String>,
    operation_id: Option<String>,
    owner_approval: Option<OwnerApproval>,
    phase: Option<String>,
    recipient: Option<String>,
    source_amount_atomic: Option<String>,
    source_transaction: Option<String>,
    state: Option<String>,
    updated_at: Option<String>,
    venue: Option<String>,
    version: Option<i64>,
}

impl WithdrawalOperationBuilder {
    pub fn destination_chain_id(mut self, value: i64) -> Self {
        self.destination_chain_id = Some(value);
        self
    }

    pub fn destination_currency(mut self, value: impl Into<String>) -> Self {
        self.destination_currency = Some(value.into());
        self
    }

    pub fn destination_decimals(mut self, value: i64) -> Self {
        self.destination_decimals = Some(value);
        self
    }

    pub fn destination_symbol(mut self, value: impl Into<String>) -> Self {
        self.destination_symbol = Some(value.into());
        self
    }

    pub fn destination_transaction(mut self, value: impl Into<String>) -> Self {
        self.destination_transaction = Some(value.into());
        self
    }

    pub fn error(mut self, value: impl Into<String>) -> Self {
        self.error = Some(value.into());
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

    pub fn fee_atomic(mut self, value: impl Into<String>) -> Self {
        self.fee_atomic = Some(value.into());
        self
    }

    pub fn fee_usd(mut self, value: impl Into<String>) -> Self {
        self.fee_usd = Some(value.into());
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

    pub fn next_retry_at(mut self, value: impl Into<String>) -> Self {
        self.next_retry_at = Some(value.into());
        self
    }

    pub fn operation_id(mut self, value: impl Into<String>) -> Self {
        self.operation_id = Some(value.into());
        self
    }

    pub fn owner_approval(mut self, value: OwnerApproval) -> Self {
        self.owner_approval = Some(value);
        self
    }

    pub fn phase(mut self, value: impl Into<String>) -> Self {
        self.phase = Some(value.into());
        self
    }

    pub fn recipient(mut self, value: impl Into<String>) -> Self {
        self.recipient = Some(value.into());
        self
    }

    pub fn source_amount_atomic(mut self, value: impl Into<String>) -> Self {
        self.source_amount_atomic = Some(value.into());
        self
    }

    pub fn source_transaction(mut self, value: impl Into<String>) -> Self {
        self.source_transaction = Some(value.into());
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

    /// Consumes the builder and constructs a [`WithdrawalOperation`].
    /// This method will fail if any of the following fields are not set:
    /// - [`destination_chain_id`](WithdrawalOperationBuilder::destination_chain_id)
    /// - [`destination_currency`](WithdrawalOperationBuilder::destination_currency)
    /// - [`destination_decimals`](WithdrawalOperationBuilder::destination_decimals)
    /// - [`destination_symbol`](WithdrawalOperationBuilder::destination_symbol)
    /// - [`expected_credit_atomic`](WithdrawalOperationBuilder::expected_credit_atomic)
    /// - [`expires_at`](WithdrawalOperationBuilder::expires_at)
    /// - [`kind`](WithdrawalOperationBuilder::kind)
    /// - [`minimum_credit_atomic`](WithdrawalOperationBuilder::minimum_credit_atomic)
    /// - [`operation_id`](WithdrawalOperationBuilder::operation_id)
    /// - [`phase`](WithdrawalOperationBuilder::phase)
    /// - [`recipient`](WithdrawalOperationBuilder::recipient)
    /// - [`source_amount_atomic`](WithdrawalOperationBuilder::source_amount_atomic)
    /// - [`state`](WithdrawalOperationBuilder::state)
    /// - [`updated_at`](WithdrawalOperationBuilder::updated_at)
    /// - [`venue`](WithdrawalOperationBuilder::venue)
    /// - [`version`](WithdrawalOperationBuilder::version)
    pub fn build(self) -> Result<WithdrawalOperation, BuildError> {
        Ok(WithdrawalOperation {
            destination_chain_id: self
                .destination_chain_id
                .ok_or_else(|| BuildError::missing_field("destination_chain_id"))?,
            destination_currency: self
                .destination_currency
                .ok_or_else(|| BuildError::missing_field("destination_currency"))?,
            destination_decimals: self
                .destination_decimals
                .ok_or_else(|| BuildError::missing_field("destination_decimals"))?,
            destination_symbol: self
                .destination_symbol
                .ok_or_else(|| BuildError::missing_field("destination_symbol"))?,
            destination_transaction: self.destination_transaction,
            error: self.error,
            expected_credit_atomic: self
                .expected_credit_atomic
                .ok_or_else(|| BuildError::missing_field("expected_credit_atomic"))?,
            expires_at: self
                .expires_at
                .ok_or_else(|| BuildError::missing_field("expires_at"))?,
            fee_atomic: self.fee_atomic,
            fee_usd: self.fee_usd,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
            minimum_credit_atomic: self
                .minimum_credit_atomic
                .ok_or_else(|| BuildError::missing_field("minimum_credit_atomic"))?,
            next_retry_at: self.next_retry_at,
            operation_id: self
                .operation_id
                .ok_or_else(|| BuildError::missing_field("operation_id"))?,
            owner_approval: self.owner_approval,
            phase: self
                .phase
                .ok_or_else(|| BuildError::missing_field("phase"))?,
            recipient: self
                .recipient
                .ok_or_else(|| BuildError::missing_field("recipient"))?,
            source_amount_atomic: self
                .source_amount_atomic
                .ok_or_else(|| BuildError::missing_field("source_amount_atomic"))?,
            source_transaction: self.source_transaction,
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
