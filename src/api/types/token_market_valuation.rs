pub use crate::prelude::*;

/// Token price and market capitalization in US dollars and the chain's native or quote-token display units.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenMarketValuation {
    /// Token market capitalization.
    #[serde(rename = "marketCapNative")]
    #[serde(with = "crate::core::number_serializers")]
    pub market_cap_native: f64,
    /// Exact decimal string for `marketCapNative`.
    #[serde(rename = "marketCapNativeStr")]
    pub market_cap_native_str: String,
    /// Token market capitalization in USD.
    #[serde(rename = "marketCapUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub market_cap_usd: f64,
    /// Exact decimal string for `marketCapUsd`.
    #[serde(rename = "marketCapUsdStr")]
    pub market_cap_usd_str: String,
    /// Price of one token.
    #[serde(rename = "priceNative")]
    #[serde(with = "crate::core::number_serializers")]
    pub price_native: f64,
    /// Exact decimal string for `priceNative`.
    #[serde(rename = "priceNativeStr")]
    pub price_native_str: String,
    /// Price of one token in USD.
    #[serde(rename = "priceUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub price_usd: f64,
    /// Exact decimal string for `priceUsd`.
    #[serde(rename = "priceUsdStr")]
    pub price_usd_str: String,
}

impl TokenMarketValuation {
    pub fn builder() -> TokenMarketValuationBuilder {
        <TokenMarketValuationBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenMarketValuationBuilder {
    market_cap_native: Option<f64>,
    market_cap_native_str: Option<String>,
    market_cap_usd: Option<f64>,
    market_cap_usd_str: Option<String>,
    price_native: Option<f64>,
    price_native_str: Option<String>,
    price_usd: Option<f64>,
    price_usd_str: Option<String>,
}

impl TokenMarketValuationBuilder {
    pub fn market_cap_native(mut self, value: f64) -> Self {
        self.market_cap_native = Some(value);
        self
    }

    pub fn market_cap_native_str(mut self, value: impl Into<String>) -> Self {
        self.market_cap_native_str = Some(value.into());
        self
    }

    pub fn market_cap_usd(mut self, value: f64) -> Self {
        self.market_cap_usd = Some(value);
        self
    }

    pub fn market_cap_usd_str(mut self, value: impl Into<String>) -> Self {
        self.market_cap_usd_str = Some(value.into());
        self
    }

    pub fn price_native(mut self, value: f64) -> Self {
        self.price_native = Some(value);
        self
    }

    pub fn price_native_str(mut self, value: impl Into<String>) -> Self {
        self.price_native_str = Some(value.into());
        self
    }

    pub fn price_usd(mut self, value: f64) -> Self {
        self.price_usd = Some(value);
        self
    }

    pub fn price_usd_str(mut self, value: impl Into<String>) -> Self {
        self.price_usd_str = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TokenMarketValuation`].
    /// This method will fail if any of the following fields are not set:
    /// - [`market_cap_native`](TokenMarketValuationBuilder::market_cap_native)
    /// - [`market_cap_native_str`](TokenMarketValuationBuilder::market_cap_native_str)
    /// - [`market_cap_usd`](TokenMarketValuationBuilder::market_cap_usd)
    /// - [`market_cap_usd_str`](TokenMarketValuationBuilder::market_cap_usd_str)
    /// - [`price_native`](TokenMarketValuationBuilder::price_native)
    /// - [`price_native_str`](TokenMarketValuationBuilder::price_native_str)
    /// - [`price_usd`](TokenMarketValuationBuilder::price_usd)
    /// - [`price_usd_str`](TokenMarketValuationBuilder::price_usd_str)
    pub fn build(self) -> Result<TokenMarketValuation, BuildError> {
        Ok(TokenMarketValuation {
            market_cap_native: self
                .market_cap_native
                .ok_or_else(|| BuildError::missing_field("market_cap_native"))?,
            market_cap_native_str: self
                .market_cap_native_str
                .ok_or_else(|| BuildError::missing_field("market_cap_native_str"))?,
            market_cap_usd: self
                .market_cap_usd
                .ok_or_else(|| BuildError::missing_field("market_cap_usd"))?,
            market_cap_usd_str: self
                .market_cap_usd_str
                .ok_or_else(|| BuildError::missing_field("market_cap_usd_str"))?,
            price_native: self
                .price_native
                .ok_or_else(|| BuildError::missing_field("price_native"))?,
            price_native_str: self
                .price_native_str
                .ok_or_else(|| BuildError::missing_field("price_native_str"))?,
            price_usd: self
                .price_usd
                .ok_or_else(|| BuildError::missing_field("price_usd"))?,
            price_usd_str: self
                .price_usd_str
                .ok_or_else(|| BuildError::missing_field("price_usd_str"))?,
        })
    }
}
