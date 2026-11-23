pub use crate::prelude::*;

/// Current price of one token.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ActiveTradeCurrentPrice {
    /// Current token price in the chain’s native or quote-token currency. Use `nativeStr` when the exact decimal representation is required.
    #[serde(with = "crate::core::number_serializers")]
    pub native: f64,
    /// Exact decimal string representation of the current token price in the chain’s native or quote-token currency.
    #[serde(rename = "nativeStr")]
    pub native_str: String,
    /// Current token price in USD.
    #[serde(with = "crate::core::number_serializers")]
    pub usd: f64,
    /// Exact decimal string representation of the current token price in USD.
    #[serde(rename = "usdStr")]
    pub usd_str: String,
}

impl ActiveTradeCurrentPrice {
    pub fn builder() -> ActiveTradeCurrentPriceBuilder {
        <ActiveTradeCurrentPriceBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct ActiveTradeCurrentPriceBuilder {
    native: Option<f64>,
    native_str: Option<String>,
    usd: Option<f64>,
    usd_str: Option<String>,
}

impl ActiveTradeCurrentPriceBuilder {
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

    /// Consumes the builder and constructs a [`ActiveTradeCurrentPrice`].
    /// This method will fail if any of the following fields are not set:
    /// - [`native`](ActiveTradeCurrentPriceBuilder::native)
    /// - [`native_str`](ActiveTradeCurrentPriceBuilder::native_str)
    /// - [`usd`](ActiveTradeCurrentPriceBuilder::usd)
    /// - [`usd_str`](ActiveTradeCurrentPriceBuilder::usd_str)
    pub fn build(self) -> Result<ActiveTradeCurrentPrice, BuildError> {
        Ok(ActiveTradeCurrentPrice {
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
