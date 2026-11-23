pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct FundingOperation {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(rename = "expectedCreditAtomic")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_credit_atomic: Option<String>,
    #[serde(rename = "nextRetryAt")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next_retry_at: Option<String>,
    #[serde(rename = "operationId")]
    pub operation_id: String,
    pub phase: String,
    #[serde(rename = "sourceAmountAtomic")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_amount_atomic: Option<String>,
    #[serde(rename = "sourceTransaction")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_transaction: Option<String>,
    pub state: String,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
    pub venue: String,
    pub version: i64,
}

impl FundingOperation {
    pub fn builder() -> FundingOperationBuilder {
        <FundingOperationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FundingOperationBuilder {
    error: Option<String>,
    expected_credit_atomic: Option<String>,
    next_retry_at: Option<String>,
    operation_id: Option<String>,
    phase: Option<String>,
    source_amount_atomic: Option<String>,
    source_transaction: Option<String>,
    state: Option<String>,
    updated_at: Option<String>,
    venue: Option<String>,
    version: Option<i64>,
}

impl FundingOperationBuilder {
    pub fn error(mut self, value: impl Into<String>) -> Self {
        self.error = Some(value.into());
        self
    }

    pub fn expected_credit_atomic(mut self, value: impl Into<String>) -> Self {
        self.expected_credit_atomic = Some(value.into());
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

    pub fn phase(mut self, value: impl Into<String>) -> Self {
        self.phase = Some(value.into());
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

    /// Consumes the builder and constructs a [`FundingOperation`].
    /// This method will fail if any of the following fields are not set:
    /// - [`operation_id`](FundingOperationBuilder::operation_id)
    /// - [`phase`](FundingOperationBuilder::phase)
    /// - [`state`](FundingOperationBuilder::state)
    /// - [`updated_at`](FundingOperationBuilder::updated_at)
    /// - [`venue`](FundingOperationBuilder::venue)
    /// - [`version`](FundingOperationBuilder::version)
    pub fn build(self) -> Result<FundingOperation, BuildError> {
        Ok(FundingOperation {
            error: self.error,
            expected_credit_atomic: self.expected_credit_atomic,
            next_retry_at: self.next_retry_at,
            operation_id: self
                .operation_id
                .ok_or_else(|| BuildError::missing_field("operation_id"))?,
            phase: self
                .phase
                .ok_or_else(|| BuildError::missing_field("phase"))?,
            source_amount_atomic: self.source_amount_atomic,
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
