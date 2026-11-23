pub use crate::prelude::*;

/// Market capitalization at the confirmed swap’s entry price, expressed in the chain’s native currency and US dollars.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TradeSwapMarketCap {
    /// Market capitalization at the swap price, in native currency.
    #[serde(with = "crate::core::number_serializers")]
    pub native: f64,
    /// Market capitalization at the swap price, in USD.
    #[serde(with = "crate::core::number_serializers")]
    pub usd: f64,
}

impl TradeSwapMarketCap {
    pub fn builder() -> TradeSwapMarketCapBuilder {
        <TradeSwapMarketCapBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeSwapMarketCapBuilder {
    native: Option<f64>,
    usd: Option<f64>,
}

impl TradeSwapMarketCapBuilder {
    pub fn native(mut self, value: f64) -> Self {
        self.native = Some(value);
        self
    }

    pub fn usd(mut self, value: f64) -> Self {
        self.usd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeSwapMarketCap`].
    /// This method will fail if any of the following fields are not set:
    /// - [`native`](TradeSwapMarketCapBuilder::native)
    /// - [`usd`](TradeSwapMarketCapBuilder::usd)
    pub fn build(self) -> Result<TradeSwapMarketCap, BuildError> {
        Ok(TradeSwapMarketCap {
            native: self
                .native
                .ok_or_else(|| BuildError::missing_field("native"))?,
            usd: self.usd.ok_or_else(|| BuildError::missing_field("usd"))?,
        })
    }
}
