pub use crate::prelude::*;

/// Fees paid across the trade's confirmed swaps.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TradeBaseTotalFees {
    /// Cumulative transaction fees for confirmed BUY and SELL swaps, denominated in the chain's native/quote-token currency.
    #[serde(with = "crate::core::number_serializers")]
    pub native: f64,
    /// Exact decimal string representation of totalFees.native in the chain's native/quote-token currency.
    #[serde(rename = "nativeStr")]
    pub native_str: String,
    /// Cumulative transaction fees for confirmed BUY and SELL swaps, expressed in USD.
    #[serde(with = "crate::core::number_serializers")]
    pub usd: f64,
    /// Exact decimal string representation of totalFees.usd in USD.
    #[serde(rename = "usdStr")]
    pub usd_str: String,
}

impl TradeBaseTotalFees {
    pub fn builder() -> TradeBaseTotalFeesBuilder {
        <TradeBaseTotalFeesBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeBaseTotalFeesBuilder {
    native: Option<f64>,
    native_str: Option<String>,
    usd: Option<f64>,
    usd_str: Option<String>,
}

impl TradeBaseTotalFeesBuilder {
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

    /// Consumes the builder and constructs a [`TradeBaseTotalFees`].
    /// This method will fail if any of the following fields are not set:
    /// - [`native`](TradeBaseTotalFeesBuilder::native)
    /// - [`native_str`](TradeBaseTotalFeesBuilder::native_str)
    /// - [`usd`](TradeBaseTotalFeesBuilder::usd)
    /// - [`usd_str`](TradeBaseTotalFeesBuilder::usd_str)
    pub fn build(self) -> Result<TradeBaseTotalFees, BuildError> {
        Ok(TradeBaseTotalFees {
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
