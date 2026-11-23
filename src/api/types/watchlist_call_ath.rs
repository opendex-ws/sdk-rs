pub use crate::prelude::*;

/// Post-call all-time-high values for a watchlist call. The market-capitalization and price fields are the highest values observed after the call; native values use the pair’s native or quote-token currency.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct WatchlistCallAth {
    /// Peak market capitalization reached after the call.
    #[serde(rename = "athMarketCapNative")]
    #[serde(with = "crate::core::number_serializers")]
    pub ath_market_cap_native: f64,
    /// Exact decimal string for `athMarketCapNative`.
    #[serde(rename = "athMarketCapNativeStr")]
    pub ath_market_cap_native_str: String,
    /// Peak market capitalization reached after the call, in USD.
    #[serde(rename = "athMarketCapUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub ath_market_cap_usd: f64,
    /// Exact decimal string for `athMarketCapUsd`.
    #[serde(rename = "athMarketCapUsdStr")]
    pub ath_market_cap_usd_str: String,
    /// Peak market cap after the call, divided by market cap at call time. `2` means it doubled.
    #[serde(rename = "athMultiplier")]
    #[serde(with = "crate::core::number_serializers")]
    pub ath_multiplier: f64,
    /// Peak price reached after the call.
    #[serde(rename = "athPriceNative")]
    #[serde(with = "crate::core::number_serializers")]
    pub ath_price_native: f64,
    /// Exact decimal string for `athPriceNative`.
    #[serde(rename = "athPriceNativeStr")]
    pub ath_price_native_str: String,
    /// Peak price reached after the call, in USD.
    #[serde(rename = "athPriceUsd")]
    #[serde(with = "crate::core::number_serializers")]
    pub ath_price_usd: f64,
    /// Exact decimal string for `athPriceUsd`.
    #[serde(rename = "athPriceUsdStr")]
    pub ath_price_usd_str: String,
}

impl WatchlistCallAth {
    pub fn builder() -> WatchlistCallAthBuilder {
        <WatchlistCallAthBuilder as Default>::default()
    }
}

#[derive(Clone, PartialEq, Default, Debug)]
#[non_exhaustive]
pub struct WatchlistCallAthBuilder {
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

impl WatchlistCallAthBuilder {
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

    /// Consumes the builder and constructs a [`WatchlistCallAth`].
    /// This method will fail if any of the following fields are not set:
    /// - [`ath_market_cap_native`](WatchlistCallAthBuilder::ath_market_cap_native)
    /// - [`ath_market_cap_native_str`](WatchlistCallAthBuilder::ath_market_cap_native_str)
    /// - [`ath_market_cap_usd`](WatchlistCallAthBuilder::ath_market_cap_usd)
    /// - [`ath_market_cap_usd_str`](WatchlistCallAthBuilder::ath_market_cap_usd_str)
    /// - [`ath_multiplier`](WatchlistCallAthBuilder::ath_multiplier)
    /// - [`ath_price_native`](WatchlistCallAthBuilder::ath_price_native)
    /// - [`ath_price_native_str`](WatchlistCallAthBuilder::ath_price_native_str)
    /// - [`ath_price_usd`](WatchlistCallAthBuilder::ath_price_usd)
    /// - [`ath_price_usd_str`](WatchlistCallAthBuilder::ath_price_usd_str)
    pub fn build(self) -> Result<WatchlistCallAth, BuildError> {
        Ok(WatchlistCallAth {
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
