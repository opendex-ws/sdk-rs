pub use crate::prelude::*;

/// Where a wallet's funds came from.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct FundingSourcePreview {
    /// How much was transferred, in whole units of `asset`.
    pub amount: String,
    /// The asset that was transferred.
    pub asset: FundingAsset,
    /// Address the funding is really attributed to, when the transfers lead further back than `sourceAddress`.
    #[serde(rename = "attributedAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub attributed_address: Option<String>,
    /// How much to trust the attribution.
    pub confidence: String,
    /// What kind of entity the funding source is.
    #[serde(rename = "entityType")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entity_type: Option<FundingSourcePreviewEntityType>,
    /// When the funding transfer happened.
    #[serde(rename = "fundingTime")]
    pub funding_time: ReadableTimestamp,
    /// How many transfers back the attributed source is. `1` means it sent the
    /// funds directly.
    #[serde(rename = "hopCount")]
    pub hop_count: i64,
    /// Known name for the funding source, such as an exchange.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Who supplied the label.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    /// Address that sent the funds directly.
    #[serde(rename = "sourceAddress")]
    pub source_address: String,
    /// Signature of the transaction that moved the funds.
    #[serde(rename = "transactionSignature")]
    pub transaction_signature: String,
}

impl FundingSourcePreview {
    pub fn builder() -> FundingSourcePreviewBuilder {
        <FundingSourcePreviewBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct FundingSourcePreviewBuilder {
    amount: Option<String>,
    asset: Option<FundingAsset>,
    attributed_address: Option<String>,
    confidence: Option<String>,
    entity_type: Option<FundingSourcePreviewEntityType>,
    funding_time: Option<ReadableTimestamp>,
    hop_count: Option<i64>,
    label: Option<String>,
    provider: Option<String>,
    source_address: Option<String>,
    transaction_signature: Option<String>,
}

impl FundingSourcePreviewBuilder {
    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    pub fn asset(mut self, value: FundingAsset) -> Self {
        self.asset = Some(value);
        self
    }

    pub fn attributed_address(mut self, value: impl Into<String>) -> Self {
        self.attributed_address = Some(value.into());
        self
    }

    pub fn confidence(mut self, value: impl Into<String>) -> Self {
        self.confidence = Some(value.into());
        self
    }

    pub fn entity_type(mut self, value: FundingSourcePreviewEntityType) -> Self {
        self.entity_type = Some(value);
        self
    }

    pub fn funding_time(mut self, value: ReadableTimestamp) -> Self {
        self.funding_time = Some(value);
        self
    }

    pub fn hop_count(mut self, value: i64) -> Self {
        self.hop_count = Some(value);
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

    pub fn transaction_signature(mut self, value: impl Into<String>) -> Self {
        self.transaction_signature = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`FundingSourcePreview`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](FundingSourcePreviewBuilder::amount)
    /// - [`asset`](FundingSourcePreviewBuilder::asset)
    /// - [`confidence`](FundingSourcePreviewBuilder::confidence)
    /// - [`funding_time`](FundingSourcePreviewBuilder::funding_time)
    /// - [`hop_count`](FundingSourcePreviewBuilder::hop_count)
    /// - [`source_address`](FundingSourcePreviewBuilder::source_address)
    /// - [`transaction_signature`](FundingSourcePreviewBuilder::transaction_signature)
    pub fn build(self) -> Result<FundingSourcePreview, BuildError> {
        Ok(FundingSourcePreview {
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            asset: self
                .asset
                .ok_or_else(|| BuildError::missing_field("asset"))?,
            attributed_address: self.attributed_address,
            confidence: self
                .confidence
                .ok_or_else(|| BuildError::missing_field("confidence"))?,
            entity_type: self.entity_type,
            funding_time: self
                .funding_time
                .ok_or_else(|| BuildError::missing_field("funding_time"))?,
            hop_count: self
                .hop_count
                .ok_or_else(|| BuildError::missing_field("hop_count"))?,
            label: self.label,
            provider: self.provider,
            source_address: self
                .source_address
                .ok_or_else(|| BuildError::missing_field("source_address"))?,
            transaction_signature: self
                .transaction_signature
                .ok_or_else(|| BuildError::missing_field("transaction_signature"))?,
        })
    }
}
