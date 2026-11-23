pub use crate::prelude::*;

/// A bounded per-asset distribution of retained deposits by direct sender.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct FundingSourceBreakdown {
    /// Total transferred, in whole units of `asset`.
    pub amount: String,
    /// The asset that was transferred.
    pub asset: FundingAsset,
    /// What kind of entity the source is.
    #[serde(rename = "entityType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entity_type: Option<FundingSourceBreakdownEntityType>,
    /// Whether this row groups together every source too small to list.
    #[serde(rename = "isOther")]
    pub is_other: bool,
    /// Known name for the source, such as an exchange.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Who supplied the label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    /// Address the funds came from. Absent on the `isOther` row.
    #[serde(rename = "sourceAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_address: Option<String>,
    /// How many distinct senders this row covers. Always `1` unless `isOther`.
    #[serde(rename = "sourceCount")]
    pub source_count: i64,
    /// How many transfers this row covers.
    #[serde(rename = "transferCount")]
    pub transfer_count: i64,
}

impl FundingSourceBreakdown {
    pub fn builder() -> FundingSourceBreakdownBuilder {
        <FundingSourceBreakdownBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FundingSourceBreakdownBuilder {
    amount: Option<String>,
    asset: Option<FundingAsset>,
    entity_type: Option<FundingSourceBreakdownEntityType>,
    is_other: Option<bool>,
    label: Option<String>,
    provider: Option<String>,
    source_address: Option<String>,
    source_count: Option<i64>,
    transfer_count: Option<i64>,
}

impl FundingSourceBreakdownBuilder {
    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    pub fn asset(mut self, value: FundingAsset) -> Self {
        self.asset = Some(value);
        self
    }

    pub fn entity_type(mut self, value: FundingSourceBreakdownEntityType) -> Self {
        self.entity_type = Some(value);
        self
    }

    pub fn is_other(mut self, value: bool) -> Self {
        self.is_other = Some(value);
        self
    }

    pub fn label(mut self, value: impl Into<String>) -> Self {
        self.label = Some(value.into());
        self
    }

    pub fn provider(mut self, value: impl Into<String>) -> Self {
        self.provider = Some(value.into());
        self
    }

    pub fn source_address(mut self, value: impl Into<String>) -> Self {
        self.source_address = Some(value.into());
        self
    }

    pub fn source_count(mut self, value: i64) -> Self {
        self.source_count = Some(value);
        self
    }

    pub fn transfer_count(mut self, value: i64) -> Self {
        self.transfer_count = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`FundingSourceBreakdown`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](FundingSourceBreakdownBuilder::amount)
    /// - [`asset`](FundingSourceBreakdownBuilder::asset)
    /// - [`is_other`](FundingSourceBreakdownBuilder::is_other)
    /// - [`source_count`](FundingSourceBreakdownBuilder::source_count)
    /// - [`transfer_count`](FundingSourceBreakdownBuilder::transfer_count)
    pub fn build(self) -> Result<FundingSourceBreakdown, BuildError> {
        Ok(FundingSourceBreakdown {
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            asset: self
                .asset
                .ok_or_else(|| BuildError::missing_field("asset"))?,
            entity_type: self.entity_type,
            is_other: self
                .is_other
                .ok_or_else(|| BuildError::missing_field("is_other"))?,
            label: self.label,
            provider: self.provider,
            source_address: self.source_address,
            source_count: self
                .source_count
                .ok_or_else(|| BuildError::missing_field("source_count"))?,
            transfer_count: self
                .transfer_count
                .ok_or_else(|| BuildError::missing_field("transfer_count"))?,
        })
    }
}
