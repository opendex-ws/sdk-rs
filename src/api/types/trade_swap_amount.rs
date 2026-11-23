pub use crate::prelude::*;

/// Amounts for a confirmed swap in the chain’s native currency and their equivalent value in US dollars.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TradeSwapAmount {
    /// Value of the swap in native currency.
    #[serde(with = "crate::core::number_serializers")]
    pub native: f64,
    /// Value of the swap in USD, excluding fees, valued at swap time rather than now.
    #[serde(with = "crate::core::number_serializers")]
    pub usd: f64,
}

impl TradeSwapAmount {
    pub fn builder() -> TradeSwapAmountBuilder {
        <TradeSwapAmountBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TradeSwapAmountBuilder {
    native: Option<f64>,
    usd: Option<f64>,
}

impl TradeSwapAmountBuilder {
    pub fn native(mut self, value: f64) -> Self {
        self.native = Some(value);
        self
    }

    pub fn usd(mut self, value: f64) -> Self {
        self.usd = Some(value);
        self
    }

    /// Consumes the builder and constructs a [`TradeSwapAmount`].
    /// This method will fail if any of the following fields are not set:
    /// - [`native`](TradeSwapAmountBuilder::native)
    /// - [`usd`](TradeSwapAmountBuilder::usd)
    pub fn build(self) -> Result<TradeSwapAmount, BuildError> {
        Ok(TradeSwapAmount {
            native: self
                .native
                .ok_or_else(|| BuildError::missing_field("native"))?,
            usd: self.usd.ok_or_else(|| BuildError::missing_field("usd"))?,
        })
    }
}
