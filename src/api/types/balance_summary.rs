pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct BalanceSummary {
    pub available: bool,
    #[serde(rename = "availableAtomic")]
    pub available_atomic: String,
    #[serde(rename = "blockingOperationId")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocking_operation_id: Option<String>,
    #[serde(rename = "blockingOperationType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocking_operation_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(rename = "reservedAtomic")]
    pub reserved_atomic: String,
    #[serde(rename = "totalAtomic")]
    pub total_atomic: String,
    #[serde(rename = "updatedAt")]
    pub updated_at: String,
}

impl BalanceSummary {
    pub fn builder() -> BalanceSummaryBuilder {
        <BalanceSummaryBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct BalanceSummaryBuilder {
    available: Option<bool>,
    available_atomic: Option<String>,
    blocking_operation_id: Option<String>,
    blocking_operation_type: Option<String>,
    error: Option<String>,
    reserved_atomic: Option<String>,
    total_atomic: Option<String>,
    updated_at: Option<String>,
}

impl BalanceSummaryBuilder {
    pub fn available(mut self, value: bool) -> Self {
        self.available = Some(value);
        self
    }

    pub fn available_atomic(mut self, value: impl Into<String>) -> Self {
        self.available_atomic = Some(value.into());
        self
    }

    pub fn blocking_operation_id(mut self, value: impl Into<String>) -> Self {
        self.blocking_operation_id = Some(value.into());
        self
    }

    pub fn blocking_operation_type(mut self, value: impl Into<String>) -> Self {
        self.blocking_operation_type = Some(value.into());
        self
    }

    pub fn error(mut self, value: impl Into<String>) -> Self {
        self.error = Some(value.into());
        self
    }

    pub fn reserved_atomic(mut self, value: impl Into<String>) -> Self {
        self.reserved_atomic = Some(value.into());
        self
    }

    pub fn total_atomic(mut self, value: impl Into<String>) -> Self {
        self.total_atomic = Some(value.into());
        self
    }

    pub fn updated_at(mut self, value: impl Into<String>) -> Self {
        self.updated_at = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`BalanceSummary`].
    /// This method will fail if any of the following fields are not set:
    /// - [`available`](BalanceSummaryBuilder::available)
    /// - [`available_atomic`](BalanceSummaryBuilder::available_atomic)
    /// - [`reserved_atomic`](BalanceSummaryBuilder::reserved_atomic)
    /// - [`total_atomic`](BalanceSummaryBuilder::total_atomic)
    /// - [`updated_at`](BalanceSummaryBuilder::updated_at)
    pub fn build(self) -> Result<BalanceSummary, BuildError> {
        Ok(BalanceSummary {
            available: self
                .available
                .ok_or_else(|| BuildError::missing_field("available"))?,
            available_atomic: self
                .available_atomic
                .ok_or_else(|| BuildError::missing_field("available_atomic"))?,
            blocking_operation_id: self.blocking_operation_id,
            blocking_operation_type: self.blocking_operation_type,
            error: self.error,
            reserved_atomic: self
                .reserved_atomic
                .ok_or_else(|| BuildError::missing_field("reserved_atomic"))?,
            total_atomic: self
                .total_atomic
                .ok_or_else(|| BuildError::missing_field("total_atomic"))?,
            updated_at: self
                .updated_at
                .ok_or_else(|| BuildError::missing_field("updated_at"))?,
        })
    }
}
