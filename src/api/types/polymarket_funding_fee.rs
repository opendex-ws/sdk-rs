pub use crate::prelude::*;

/// A Solana fee of the funding payment.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PolymarketFundingFee {
    /// Lamports.
    #[serde(rename = "amountAtomic")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amount_atomic: Option<String>,
    /// Always `SOL`.
    pub asset: String,
    /// `source_network` or `rent`.
    pub kind: String,
}

impl PolymarketFundingFee {
    pub fn builder() -> PolymarketFundingFeeBuilder {
        <PolymarketFundingFeeBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PolymarketFundingFeeBuilder {
    amount_atomic: Option<String>,
    asset: Option<String>,
    kind: Option<String>,
}

impl PolymarketFundingFeeBuilder {
    pub fn amount_atomic(mut self, value: impl Into<String>) -> Self {
        self.amount_atomic = Some(value.into());
        self
    }

    pub fn asset(mut self, value: impl Into<String>) -> Self {
        self.asset = Some(value.into());
        self
    }

    pub fn kind(mut self, value: impl Into<String>) -> Self {
        self.kind = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PolymarketFundingFee`].
    /// This method will fail if any of the following fields are not set:
    /// - [`asset`](PolymarketFundingFeeBuilder::asset)
    /// - [`kind`](PolymarketFundingFeeBuilder::kind)
    pub fn build(self) -> Result<PolymarketFundingFee, BuildError> {
        Ok(PolymarketFundingFee {
            amount_atomic: self.amount_atomic,
            asset: self
                .asset
                .ok_or_else(|| BuildError::missing_field("asset"))?,
            kind: self.kind.ok_or_else(|| BuildError::missing_field("kind"))?,
        })
    }
}
