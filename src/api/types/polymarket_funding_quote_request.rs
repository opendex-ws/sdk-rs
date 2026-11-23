pub use crate::prelude::*;

#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq, Hash)]
pub struct PolymarketFundingQuoteRequest {
    /// Decimal amount to send.
    pub amount: String,
    /// `SOL` or `USDC`.
    pub asset: String,
    /// `phantom` (a browser wallet signs) or `app_wallet` (the user's OpenDEX wallet pays).
    pub source: String,
    /// Paying Solana address. Required for `phantom`.
    #[serde(rename = "sourceAddress")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source_address: Option<String>,
}

impl PolymarketFundingQuoteRequest {
    pub fn builder() -> PolymarketFundingQuoteRequestBuilder {
        <PolymarketFundingQuoteRequestBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct PolymarketFundingQuoteRequestBuilder {
    amount: Option<String>,
    asset: Option<String>,
    source: Option<String>,
    source_address: Option<String>,
}

impl PolymarketFundingQuoteRequestBuilder {
    pub fn amount(mut self, value: impl Into<String>) -> Self {
        self.amount = Some(value.into());
        self
    }

    pub fn asset(mut self, value: impl Into<String>) -> Self {
        self.asset = Some(value.into());
        self
    }

    pub fn source(mut self, value: impl Into<String>) -> Self {
        self.source = Some(value.into());
        self
    }

    pub fn source_address(mut self, value: impl Into<String>) -> Self {
        self.source_address = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`PolymarketFundingQuoteRequest`].
    /// This method will fail if any of the following fields are not set:
    /// - [`amount`](PolymarketFundingQuoteRequestBuilder::amount)
    /// - [`asset`](PolymarketFundingQuoteRequestBuilder::asset)
    /// - [`source`](PolymarketFundingQuoteRequestBuilder::source)
    pub fn build(self) -> Result<PolymarketFundingQuoteRequest, BuildError> {
        Ok(PolymarketFundingQuoteRequest {
            amount: self
                .amount
                .ok_or_else(|| BuildError::missing_field("amount"))?,
            asset: self
                .asset
                .ok_or_else(|| BuildError::missing_field("asset"))?,
            source: self
                .source
                .ok_or_else(|| BuildError::missing_field("source"))?,
            source_address: self.source_address,
        })
    }
}
