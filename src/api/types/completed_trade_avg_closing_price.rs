pub use crate::prelude::*;

/// Average price received per token across sells.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct CompletedTradeAvgClosingPrice {
    /// Average closing token price in the chain’s native or quote-token denomination per token.
    #[serde(with = "crate::core::number_serializers")]
    pub native: f64,
    /// Exact decimal text for the average closing token price in the chain’s native or quote-token denomination per token.
    #[serde(rename = "nativeStr")]
    pub native_str: String,
    /// Average closing token price in US dollars per token.
    #[serde(with = "crate::core::number_serializers")]
    pub usd: f64,
    /// Exact decimal text for the average closing token price in US dollars per token.
    #[serde(rename = "usdStr")]
    pub usd_str: String,
}

impl CompletedTradeAvgClosingPrice {
    pub fn builder() -> CompletedTradeAvgClosingPriceBuilder {
        <CompletedTradeAvgClosingPriceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct CompletedTradeAvgClosingPriceBuilder {
    native: Option<f64>,
    native_str: Option<String>,
    usd: Option<f64>,
    usd_str: Option<String>,
}

impl CompletedTradeAvgClosingPriceBuilder {
    pub fn native(mut self, value: f64) -> Self {
        self.native = Some(value);
        self
    }

    pub fn native_str(mut self, value: impl Into<String>) -> Self {
        self.native_str = Some(value.into());
        self
    }

    pub fn usd(mut self, value: f64) -> Self {
        self.usd = Some(value);
        self
    }

    pub fn usd_str(mut self, value: impl Into<String>) -> Self {
        self.usd_str = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`CompletedTradeAvgClosingPrice`].
    /// This method will fail if any of the following fields are not set:
    /// - [`native`](CompletedTradeAvgClosingPriceBuilder::native)
    /// - [`native_str`](CompletedTradeAvgClosingPriceBuilder::native_str)
    /// - [`usd`](CompletedTradeAvgClosingPriceBuilder::usd)
    /// - [`usd_str`](CompletedTradeAvgClosingPriceBuilder::usd_str)
    pub fn build(self) -> Result<CompletedTradeAvgClosingPrice, BuildError> {
        Ok(CompletedTradeAvgClosingPrice {
            native: self
                .native
                .ok_or_else(|| BuildError::missing_field("native"))?,
            native_str: self
                .native_str
                .ok_or_else(|| BuildError::missing_field("native_str"))?,
            usd: self.usd.ok_or_else(|| BuildError::missing_field("usd"))?,
            usd_str: self
                .usd_str
                .ok_or_else(|| BuildError::missing_field("usd_str"))?,
        })
    }
}
