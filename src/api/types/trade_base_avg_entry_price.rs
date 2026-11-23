pub use crate::prelude::*;

/// Average price paid per token across confirmed buys, excluding fees. Both values are 0 before any buy confirms.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TradeBaseAvgEntryPrice {
    /// Average price paid per token in the chain's native currency.
    #[serde(with = "crate::core::number_serializers")]
    pub native: f64,
    /// Exact decimal string representation of `avgEntryPrice.native` in the chain's native currency.
    #[serde(rename = "nativeStr")]
    pub native_str: String,
    /// Average price paid per token in US dollars.
    #[serde(with = "crate::core::number_serializers")]
    pub usd: f64,
    /// Exact decimal string representation of `avgEntryPrice.usd` in US dollars.
    #[serde(rename = "usdStr")]
    pub usd_str: String,
}

impl TradeBaseAvgEntryPrice {
    pub fn builder() -> TradeBaseAvgEntryPriceBuilder {
        <TradeBaseAvgEntryPriceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeBaseAvgEntryPriceBuilder {
    native: Option<f64>,
    native_str: Option<String>,
    usd: Option<f64>,
    usd_str: Option<String>,
}

impl TradeBaseAvgEntryPriceBuilder {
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

    /// Consumes the builder and constructs a [`TradeBaseAvgEntryPrice`].
    /// This method will fail if any of the following fields are not set:
    /// - [`native`](TradeBaseAvgEntryPriceBuilder::native)
    /// - [`native_str`](TradeBaseAvgEntryPriceBuilder::native_str)
    /// - [`usd`](TradeBaseAvgEntryPriceBuilder::usd)
    /// - [`usd_str`](TradeBaseAvgEntryPriceBuilder::usd_str)
    pub fn build(self) -> Result<TradeBaseAvgEntryPrice, BuildError> {
        Ok(TradeBaseAvgEntryPrice {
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
