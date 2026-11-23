pub use crate::prelude::*;

/// All-time-high market-cap and token-price values in USD and the chain-native or quote-token denomination, with exact decimal string companions and a non-negative multiplier relative to the applicable baseline.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct TokenMarketAth {
    /// Highest market capitalization the token has reached.
    #[serde(rename = "athMarketCapNative")]
    #[serde(with = "crate::core::number_serializers")]
    pub ath_market_cap_native: f64,
    /// Exact decimal string for `athMarketCapNative`.
    #[serde(rename = "athMarketCapNativeStr")]
    pub ath_market_cap_native_str: String,
    /// Highest market capitalization the token has reached, in USD.
    #[serde(rename = "athMarketCapUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub ath_market_cap_usd: f64,
    /// Exact decimal string for `athMarketCapUsd`.
    #[serde(rename = "athMarketCapUsdStr")]
    pub ath_market_cap_usd_str: String,
    /// How many times the all-time-high market cap exceeds the baseline, as a multiplier rather than a percentage.
    #[serde(rename = "athMultiplier")]
    #[serde(with = "crate::core::number_serializers")]
    pub ath_multiplier: f64,
    /// Highest price the token has reached.
    #[serde(rename = "athPriceNative")]
    #[serde(with = "crate::core::number_serializers")]
    pub ath_price_native: f64,
    /// Exact decimal string for `athPriceNative`.
    #[serde(rename = "athPriceNativeStr")]
    pub ath_price_native_str: String,
    /// Highest price the token has reached, in USD.
    #[serde(rename = "athPriceUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub ath_price_usd: f64,
    /// Exact decimal string for `athPriceUsd`.
    #[serde(rename = "athPriceUsdStr")]
    pub ath_price_usd_str: String,
}

impl TokenMarketAth {
    pub fn builder() -> TokenMarketAthBuilder {
        <TokenMarketAthBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct TokenMarketAthBuilder {
    ath_market_cap_native: Option<f64>,
    ath_market_cap_native_str: Option<String>,
    ath_market_cap_usd: Option<f64>,
    ath_market_cap_usd_str: Option<String>,
    ath_multiplier: Option<f64>,
    ath_price_native: Option<f64>,
    ath_price_native_str: Option<String>,
    ath_price_usd: Option<f64>,
    ath_price_usd_str: Option<String>,
}

impl TokenMarketAthBuilder {
    pub fn ath_market_cap_native(mut self, value: f64) -> Self {
        self.ath_market_cap_native = Some(value);
        self
    }

    pub fn ath_market_cap_native_str(mut self, value: impl Into<String>) -> Self {
        self.ath_market_cap_native_str = Some(value.into());
        self
    }

    pub fn ath_market_cap_usd(mut self, value: f64) -> Self {
        self.ath_market_cap_usd = Some(value);
        self
    }

    pub fn ath_market_cap_usd_str(mut self, value: impl Into<String>) -> Self {
        self.ath_market_cap_usd_str = Some(value.into());
        self
    }

    pub fn ath_multiplier(mut self, value: f64) -> Self {
        self.ath_multiplier = Some(value);
        self
    }

    pub fn ath_price_native(mut self, value: f64) -> Self {
        self.ath_price_native = Some(value);
        self
    }

    pub fn ath_price_native_str(mut self, value: impl Into<String>) -> Self {
        self.ath_price_native_str = Some(value.into());
        self
    }

    pub fn ath_price_usd(mut self, value: f64) -> Self {
        self.ath_price_usd = Some(value);
        self
    }

    pub fn ath_price_usd_str(mut self, value: impl Into<String>) -> Self {
        self.ath_price_usd_str = Some(value.into());
        self
    }

    /// Consumes the builder and constructs a [`TokenMarketAth`].
    /// This method will fail if any of the following fields are not set:
    /// - [`ath_market_cap_native`](TokenMarketAthBuilder::ath_market_cap_native)
    /// - [`ath_market_cap_native_str`](TokenMarketAthBuilder::ath_market_cap_native_str)
    /// - [`ath_market_cap_usd`](TokenMarketAthBuilder::ath_market_cap_usd)
    /// - [`ath_market_cap_usd_str`](TokenMarketAthBuilder::ath_market_cap_usd_str)
    /// - [`ath_multiplier`](TokenMarketAthBuilder::ath_multiplier)
    /// - [`ath_price_native`](TokenMarketAthBuilder::ath_price_native)
    /// - [`ath_price_native_str`](TokenMarketAthBuilder::ath_price_native_str)
    /// - [`ath_price_usd`](TokenMarketAthBuilder::ath_price_usd)
    /// - [`ath_price_usd_str`](TokenMarketAthBuilder::ath_price_usd_str)
    pub fn build(self) -> Result<TokenMarketAth, BuildError> {
        Ok(TokenMarketAth {
            ath_market_cap_native: self
                .ath_market_cap_native
                .ok_or_else(|| BuildError::missing_field("ath_market_cap_native"))?,
            ath_market_cap_native_str: self
                .ath_market_cap_native_str
                .ok_or_else(|| BuildError::missing_field("ath_market_cap_native_str"))?,
            ath_market_cap_usd: self
                .ath_market_cap_usd
                .ok_or_else(|| BuildError::missing_field("ath_market_cap_usd"))?,
            ath_market_cap_usd_str: self
                .ath_market_cap_usd_str
                .ok_or_else(|| BuildError::missing_field("ath_market_cap_usd_str"))?,
            ath_multiplier: self
                .ath_multiplier
                .ok_or_else(|| BuildError::missing_field("ath_multiplier"))?,
            ath_price_native: self
                .ath_price_native
                .ok_or_else(|| BuildError::missing_field("ath_price_native"))?,
            ath_price_native_str: self
                .ath_price_native_str
                .ok_or_else(|| BuildError::missing_field("ath_price_native_str"))?,
            ath_price_usd: self
                .ath_price_usd
                .ok_or_else(|| BuildError::missing_field("ath_price_usd"))?,
            ath_price_usd_str: self
                .ath_price_usd_str
                .ok_or_else(|| BuildError::missing_field("ath_price_usd_str"))?,
        })
    }
}
