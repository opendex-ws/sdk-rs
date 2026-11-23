pub use crate::prelude::*;

/// Per-token trade price in the chain’s native currency and US dollars.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TradeSwapPrice {
    /// Price per token in native currency.
    #[serde(with = "crate::core::number_serializers")]
    pub native: f64,
    /// Price per token in USD. Uses the historical price when available, otherwise the current one.
    #[serde(with = "crate::core::number_serializers")]
    pub usd: f64,
}

impl TradeSwapPrice {
    pub fn builder() -> TradeSwapPriceBuilder {
        <TradeSwapPriceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeSwapPriceBuilder {
    native: Option<f64>,
    usd: Option<f64>,
}

impl TradeSwapPriceBuilder {
    pub fn native(mut self, value: f64) -> Self {
        self.native = Some(value);
        self
    }

    pub fn usd(mut self, value: f64) -> Self {
        self.usd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeSwapPrice`].
    /// This method will fail if any of the following fields are not set:
    /// - [`native`](TradeSwapPriceBuilder::native)
    /// - [`usd`](TradeSwapPriceBuilder::usd)
    pub fn build(self) -> Result<TradeSwapPrice, BuildError> {
        Ok(TradeSwapPrice {
            native: self
                .native
                .ok_or_else(|| BuildError::missing_field("native"))?,
            usd: self.usd.ok_or_else(|| BuildError::missing_field("usd"))?,
        })
    }
}
